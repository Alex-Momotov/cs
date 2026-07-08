pub mod ls;
pub mod rename;
pub mod rm;

use crate::session::Session;

/// Resolves an id, an unambiguous id prefix, or an exact name to one session.
/// Exits with an error rather than guessing when a match is ambiguous — this
/// is the one place a wrong match would delete the wrong session.
pub(crate) fn find_session<'a>(sessions: &'a [Session], query: &str) -> &'a Session {
    if let Some(s) = sessions.iter().find(|s| s.id() == query) {
        return s;
    }

    let id_matches: Vec<&Session> = sessions
        .iter()
        .filter(|s| s.id().starts_with(query))
        .collect();
    match id_matches.as_slice() {
        [one] => return one,
        [] => {}
        _ => {
            eprintln!(
                "error: '{}' matches multiple sessions by id prefix, use a longer prefix",
                query
            );
            std::process::exit(1);
        }
    }

    let name_matches: Vec<&Session> = sessions.iter().filter(|s| s.name() == query).collect();
    match name_matches.as_slice() {
        [one] => one,
        [] => {
            eprintln!(
                "error: no session matching '{}' in this directory (by id or name)",
                query
            );
            std::process::exit(1);
        }
        _ => {
            eprintln!(
                "error: '{}' matches multiple sessions by name, use the session id instead",
                query
            );
            std::process::exit(1);
        }
    }
}

pub(crate) fn confirm(prompt: &str) -> std::io::Result<bool> {
    use std::io::Write;
    print!("{} [y/N] ", prompt);
    std::io::stdout().flush()?;
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    Ok(input.trim().eq_ignore_ascii_case("y"))
}
