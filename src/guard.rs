use crate::paths;

pub struct GuardError(pub String);

impl std::fmt::Display for GuardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Verify the on-disk layout still matches what this tool was built against.
/// Claude Code's internal storage format is undocumented and can change
/// between versions, so every command checks this first and refuses to
/// proceed rather than silently doing the wrong thing.
pub fn verify() -> Result<(), GuardError> {
    require_dir(&paths::claude_home(), "Claude Code config directory")?;
    require_dir(&paths::projects_dir(), "Claude Code sessions directory")?;
    require_dir(
        &paths::file_history_dir(),
        "Claude Code checkpoint directory",
    )?;
    Ok(())
}

fn require_dir(path: &std::path::Path, what: &str) -> Result<(), GuardError> {
    if path.is_dir() {
        Ok(())
    } else {
        Err(GuardError(format!(
            "expected {} at {}, but it doesn't exist.\n\
             Claude Code's layout may have changed since this tool was built — refusing to proceed.",
            what,
            path.display()
        )))
    }
}
