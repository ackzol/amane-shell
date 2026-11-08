use std::process::ExitCode;

use clap::{Parser, Subcommand};

use amane_shell::{app::App, manage};
use std::os::unix::net::UnixStream;
mod ipc;

// --------------------------------------------------
// CLI
// --------------------------------------------------

#[derive(Debug, Parser)]
#[command(
    name = "amane",
    version,
    about = "Amane Desktop Environment",
    long_about = "Amane is a customizable desktop environment built with Rust."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start the Amane desktop environment.
    Run,

    /// Manage Amane configuration.
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },

    /// Communicate with a running Amane instance.
    Ipc {
        #[command(subcommand)]
        command: IpcCommand,
    },
}

// --------------------------------------------------
// Configuration Commands
// --------------------------------------------------

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    /// Display the loaded configuration.
    Show,

    /// Validate the configuration file.
    Validate,
}

// --------------------------------------------------
// IPC Commands
// --------------------------------------------------

#[derive(Debug, Subcommand)]
enum IpcCommand {
    /// Execute a registered IPC handler.
    Call {
        /// Registered IPC handler name.
        name: String,

        /// Arguments passed to the handler.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        arguments: Vec<String>,
    },
}

// --------------------------------------------------
// Entry Point
// --------------------------------------------------

fn main() -> ExitCode {
    match execute(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("amane: {error}");
            ExitCode::FAILURE
        }
    }
}

// --------------------------------------------------
// Command Dispatcher
// --------------------------------------------------

fn execute(cli: Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match cli.command {
        Some(Command::Run) | None => {
            App::load()?.run();

            Ok(ExitCode::SUCCESS)
        }

        Some(Command::Config { command }) => {
            execute_config(command)?;

            Ok(ExitCode::SUCCESS)
        }

        Some(Command::Ipc { command }) => execute_ipc(command),
    }
}

// --------------------------------------------------
// Configuration
// --------------------------------------------------

fn execute_config(command: ConfigCommand) -> Result<(), Box<dyn std::error::Error>> {
    let config = manage::config::load()?;

    match command {
        ConfigCommand::Show => {
            println!("{config:#?}");
        }

        ConfigCommand::Validate => {
            println!("Configuration is valid.");
        }
    }

    Ok(())
}

// --------------------------------------------------
// IPC
// --------------------------------------------------

fn execute_ipc(command: IpcCommand) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match command {
        IpcCommand::Call { name, arguments } => Ok(ipc::run(&name, &arguments)),
    }
}
