use std::path::Path;

use crate::commands::find_session;
use crate::session;

pub fn run(cwd: &Path, id: &str, new_name: &str) -> std::io::Result<()> {
    let sessions = session::list_for_dir(cwd)?;
    let target = find_session(&sessions, id);

    let live = session::list_live_processes();
    if target.is_live(&live) {
        eprintln!(
            "warning: session {} is currently open in another terminal; \
             it may overwrite this rename the next time it turns.",
            target.id()
        );
    }

    target.rename(new_name)?;
    println!("Renamed {} -> {}", target.id(), new_name);
    Ok(())
}
