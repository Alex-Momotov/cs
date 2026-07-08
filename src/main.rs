mod commands;
mod guard;
mod paths;
mod session;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "cs",
    version,
    about = "Manage Claude Code sessions for the current directory"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List sessions associated with the current directory
    Ls,
    /// Delete a session (and its file-history + subagent data)
    Rm {
        /// Session id, or an unambiguous prefix of one
        id: Option<String>,
        /// Delete every session associated with the current directory
        #[arg(long)]
        all: bool,
        /// Skip the confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,
        /// Delete even if the session is currently open in another terminal
        #[arg(long)]
        force: bool,
    },
    /// Rename a session
    Rename {
        /// Session id, or an unambiguous prefix of one
        id: String,
        /// New display name
        name: String,
    },
}

fn main() {
    if let Err(e) = guard::verify() {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }

    let cwd = std::env::current_dir().expect("cannot determine current directory");
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Ls => commands::ls::run(&cwd),
        Command::Rm {
            id,
            all,
            yes,
            force,
        } => match (all, id) {
            (true, _) => commands::rm::run_all(&cwd, yes, force),
            (false, Some(id)) => commands::rm::run_one(&cwd, &id, yes, force),
            (false, None) => {
                eprintln!("error: provide a session id, or pass --all");
                std::process::exit(1);
            }
        },
        Command::Rename { id, name } => commands::rename::run(&cwd, &id, &name),
    };

    if let Err(e) = result {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }
}
