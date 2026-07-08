use std::path::{Path, PathBuf};

pub fn claude_home() -> PathBuf {
    if let Ok(dir) = std::env::var("CLAUDE_CONFIG_DIR") {
        return PathBuf::from(dir);
    }
    dirs::home_dir()
        .expect("cannot determine home directory")
        .join(".claude")
}

pub fn projects_dir() -> PathBuf {
    claude_home().join("projects")
}

pub fn file_history_dir() -> PathBuf {
    claude_home().join("file-history")
}

pub fn sessions_registry_dir() -> PathBuf {
    claude_home().join("sessions")
}

pub fn session_env_dir() -> PathBuf {
    claude_home().join("session-env")
}

/// Claude Code's own encoding rule: the working directory path with every
/// non-alphanumeric character replaced by `-`.
pub fn encode_project_path(cwd: &Path) -> String {
    cwd.to_string_lossy()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect()
}

pub fn project_dir_for(cwd: &Path) -> PathBuf {
    projects_dir().join(encode_project_path(cwd))
}
