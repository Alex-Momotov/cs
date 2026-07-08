use std::path::Path;

use crate::session;

pub fn run(cwd: &Path) -> std::io::Result<()> {
    let sessions = session::list_for_dir(cwd)?;

    if sessions.is_empty() {
        println!("No sessions found for {}", cwd.display());
        return Ok(());
    }

    let live = session::list_live_processes();
    for s in &sessions {
        let marker = if s.is_live(&live) { "  (live)" } else { "" };
        println!("{}  {}{}", s.id(), s.name(), marker);
    }
    Ok(())
}
