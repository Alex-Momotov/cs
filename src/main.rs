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
    /// Delete sessions (and their file-history + subagent data)
    Rm {
        /// Session ids, unambiguous id prefixes, or exact names
        ids: Vec<String>,
        /// Delete every session associated with the current directory
        #[arg(long)]
        all: bool,
        /// Skip the confirmation prompt (only asked for --all)
        #[arg(short = 'y', long)]
        yes: bool,
        /// Delete even if the session is currently open in another terminal
        #[arg(long)]
        force: bool,
    },
    /// Rename a session
    Rename {
        /// Session id, an unambiguous id prefix, or its exact name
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
            ids,
            all,
            yes,
            force,
        } => match (all, ids.as_slice()) {
            (true, _) => commands::rm::run_all(&cwd, yes, force),
            (false, []) => {
                eprintln!("error: provide one or more session ids or names, or pass --all");
                std::process::exit(1);
            }
            (false, ids) => commands::rm::run(&cwd, ids, force),
        },
        Command::Rename { id, name } => commands::rename::run(&cwd, &id, &name),
    };

    if let Err(e) = result {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }
}
