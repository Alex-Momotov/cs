pub mod ls;
pub mod rename;
pub mod rm;

use crate::session::Session;

/// Resolves an id argument (exact or unambiguous prefix) to one session.
/// Exits with an error rather than guessing when a prefix is ambiguous —
/// this is the one place a wrong match would delete the wrong session.
pub(crate) fn find_session<'a>(sessions: &'a [Session], id: &str) -> &'a Session {
    if let Some(s) = sessions.iter().find(|s| s.id() == id) {
        return s;
    }

    let matches: Vec<&Session> = sessions.iter().filter(|s| s.id().starts_with(id)).collect();
    match matches.as_slice() {
        [one] => one,
        [] => {
            eprintln!("error: no session matching '{}' in this directory", id);
            std::process::exit(1);
        }
        _ => {
            eprintln!(
                "error: '{}' matches multiple sessions, use a longer id prefix",
                id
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
