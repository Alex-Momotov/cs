use serde::Deserialize;
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::paths;

/// A Claude Code session tied to the current directory. Owns every path
/// derived from its id; nothing outside this module builds those paths itself.
pub struct Session {
    id: String,
    name: String,
    transcript_path: PathBuf,
    aux_dir: PathBuf,
    file_history_dir: PathBuf,
    session_env_dir: PathBuf,
}

impl Session {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_live(&self, live: &[LiveProcess]) -> bool {
        live.iter().any(|p| p.session_id == self.id)
    }

    /// Removes the transcript plus every associated directory
    /// (subagents/tool-results, file-history checkpoints, session-env).
    /// Nothing about a session is left orphaned after this.
    pub fn delete(&self) -> std::io::Result<()> {
        if self.transcript_path.is_file() {
            fs::remove_file(&self.transcript_path)?;
        }
        if self.aux_dir.is_dir() {
            fs::remove_dir_all(&self.aux_dir)?;
        }
        if self.file_history_dir.is_dir() {
            fs::remove_dir_all(&self.file_history_dir)?;
        }
        if self.session_env_dir.is_dir() {
            fs::remove_dir_all(&self.session_env_dir)?;
        }
        Ok(())
    }

    /// Mirrors how `/rename` itself works: append a new custom-title line
    /// rather than rewriting the transcript. Last one wins on read, so this
    /// is safe even though the file format is otherwise treated as opaque.
    pub fn rename(&self, new_name: &str) -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new()
            .append(true)
            .open(&self.transcript_path)?;
        let line = serde_json::json!({
            "type": "custom-title",
            "customTitle": new_name,
            "sessionId": self.id,
        });
        writeln!(f, "{}", line)?;
        Ok(())
    }
}

pub fn list_for_dir(cwd: &Path) -> std::io::Result<Vec<Session>> {
    let project_dir = paths::project_dir_for(cwd);
    let mut sessions = Vec::new();

    if !project_dir.is_dir() {
        return Ok(sessions);
    }

    for entry in fs::read_dir(&project_dir)? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
            continue;
        }
        let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let id = id.to_string();
        let name = resolve_name(&path).unwrap_or_else(|| id.clone());
        let aux_dir = project_dir.join(&id);
        let file_history_dir = paths::file_history_dir().join(&id);
        let session_env_dir = paths::session_env_dir().join(&id);

        sessions.push(Session {
            id,
            name,
            transcript_path: path,
            aux_dir,
            file_history_dir,
            session_env_dir,
        });
    }

    sessions.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(sessions)
}

/// Resolution order matches the session picker: an explicit/derived title if
/// one has been generated, otherwise the first user prompt. Entries are
/// append-only with last-one-wins semantics, so we scan the whole file.
fn resolve_name(transcript: &Path) -> Option<String> {
    let content = fs::read_to_string(transcript).ok()?;

    let mut custom_title: Option<String> = None;
    let mut ai_title: Option<String> = None;
    let mut first_prompt: Option<String> = None;

    for line in content.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };

        match value.get("type").and_then(Value::as_str) {
            Some("custom-title") => {
                if let Some(t) = value.get("customTitle").and_then(Value::as_str) {
                    custom_title = Some(t.to_string());
                }
            }
            Some("ai-title") => {
                if let Some(t) = value.get("aiTitle").and_then(Value::as_str) {
                    ai_title = Some(t.to_string());
                }
            }
            Some("user") if first_prompt.is_none() => {
                if let Some(text) = extract_prompt_text(&value)
                    && !is_synthetic_wrapper(&text)
                {
                    first_prompt = Some(sanitize_for_display(&text));
                }
            }
            _ => {}
        }
    }

    custom_title.or(ai_title).or(first_prompt)
}

/// Local commands (e.g. `/model`) and their caveat banners are stored as
/// ordinary "user" entries but wrapped in a `<tag>...</tag>` shape rather
/// than being text someone typed — a real prompt never starts with `<`.
fn is_synthetic_wrapper(text: &str) -> bool {
    text.trim_start().starts_with('<')
}

fn sanitize_for_display(text: &str) -> String {
    let flattened: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flattened.chars().count() > 60 {
        format!("{}...", flattened.chars().take(60).collect::<String>())
    } else {
        flattened
    }
}

fn extract_prompt_text(value: &Value) -> Option<String> {
    let content = value.pointer("/message/content")?;
    if let Some(s) = content.as_str() {
        return Some(s.to_string());
    }
    content.as_array()?.iter().find_map(|item| {
        item.get("text")
            .and_then(Value::as_str)
            .map(|s| s.to_string())
    })
}

#[derive(Deserialize)]
pub struct LiveProcess {
    pub pid: u32,
    #[serde(rename = "sessionId")]
    pub session_id: String,
}

/// Currently-running `claude` processes, read from Claude Code's own live
/// registry. Used to avoid renaming/deleting a session out from under a
/// process that's still writing to it.
pub fn list_live_processes() -> Vec<LiveProcess> {
    let dir = paths::sessions_registry_dir();
    let mut out = Vec::new();

    let Ok(entries) = fs::read_dir(&dir) else {
        return out;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(proc) = serde_json::from_str::<LiveProcess>(&content) else {
            continue;
        };
        if is_pid_alive(proc.pid) {
            out.push(proc);
        }
    }

    out
}

fn is_pid_alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
