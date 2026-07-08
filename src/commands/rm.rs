use std::path::Path;

use crate::commands::{confirm, find_session};
use crate::session::{self, Session};

/// Deleting a single, explicitly-named session never prompts — you already
/// said which one. Confirmation is reserved for `--all`, where a typo in the
/// working directory could otherwise wipe out sessions you meant to keep.
pub fn run_one(cwd: &Path, query: &str, force: bool) -> std::io::Result<()> {
    let sessions = session::list_for_dir(cwd)?;
    let target = find_session(&sessions, query);

    let live = session::list_live_processes();
    if target.is_live(&live) && !force {
        eprintln!(
            "error: session {} ({}) is currently open in another terminal.\n\
             Close it, or pass --force to delete anyway.",
            target.id(),
            target.name()
        );
        std::process::exit(1);
    }

    target.delete()?;
    println!("Deleted {} ({})", target.id(), target.name());
    Ok(())
}

pub fn run_all(cwd: &Path, yes: bool, force: bool) -> std::io::Result<()> {
    let sessions = session::list_for_dir(cwd)?;
    if sessions.is_empty() {
        println!("No sessions found for {}", cwd.display());
        return Ok(());
    }

    let live = session::list_live_processes();
    let (deletable, skipped): (Vec<&Session>, Vec<&Session>) =
        sessions.iter().partition(|s| force || !s.is_live(&live));

    println!("The following sessions will be deleted:");
    for s in &deletable {
        println!("  {}  {}", s.id(), s.name());
    }
    if !skipped.is_empty() {
        println!("\nCurrently open elsewhere, skipped (use --force to include):");
        for s in &skipped {
            println!("  {}  {}", s.id(), s.name());
        }
    }

    if deletable.is_empty() {
        println!("\nNothing to delete.");
        return Ok(());
    }

    if !yes && !confirm(&format!("\nDelete {} session(s)?", deletable.len()))? {
        println!("Aborted.");
        return Ok(());
    }

    for s in &deletable {
        s.delete()?;
        println!("Deleted {} ({})", s.id(), s.name());
    }
    Ok(())
}
