use std::collections::HashSet;
use std::path::Path;

use crate::commands::{confirm, find_session};
use crate::session::{self, Session};

/// Deleting explicitly-named sessions never prompts — you already said which
/// ones. Confirmation is reserved for `--all`, where a typo in the working
/// directory could otherwise wipe out sessions you meant to keep.
///
/// Every query is resolved, and every target checked for liveness, before
/// anything is deleted: a bad id half-way through the list leaves the earlier
/// sessions intact rather than partially applying the command.
pub fn run(cwd: &Path, queries: &[String], force: bool) -> std::io::Result<()> {
    let sessions = session::list_for_dir(cwd)?;
    let mut seen = HashSet::new();
    let targets: Vec<&Session> = queries
        .iter()
        .map(|q| find_session(&sessions, q))
        .filter(|s| seen.insert(s.id()))
        .collect();

    let live = session::list_live_processes();
    if !force {
        let open: Vec<&&Session> = targets.iter().filter(|s| s.is_live(&live)).collect();
        if !open.is_empty() {
            eprintln!("error: currently open in another terminal:");
            for s in &open {
                eprintln!("  {}  {}", s.id(), s.name());
            }
            eprintln!("Close it, or pass --force to delete anyway.");
            std::process::exit(1);
        }
    }

    for target in &targets {
        target.delete()?;
        println!("Deleted {} ({})", target.id(), target.name());
    }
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
