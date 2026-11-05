use clap::{Parser, Subcommand};

use amane_shell::{App, manage};

#[derive(Parser)]
#[command(
    name = "amane",
    version,
    about = "Amane Desktop Environment"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the Amane desktop environment.
    Run,

    /// Manage application configuration.
    Config {
        #[command(subcommand)]
        command: ConfigCommands,
    },
}

#[derive(Subcommand)]
enum ConfigCommands {
    /// Display the loaded configuration.
    Show,

    /// Validate the configuration file.
    Validate,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Config { command }) => match command {
            ConfigCommands::Show => {
                match manage::config::load() {
                    Ok(config) => println!("{config:#?}"),
                    Err(error) => {
                        eprintln!("Failed to load configuration: {error}");
                        std::process::exit(1);
                    }
                }
            }

            ConfigCommands::Validate => {
                match manage::config::load() {
                    Ok(_) => println!("Configuration is valid."),
                    Err(error) => {
                        eprintln!("Configuration error: {error}");
                        std::process::exit(1);
                    }
                }
            }
        },

        Some(Commands::Run) | None => {
            App::load()
                .expect("Failed to initialize Amane")
                .run();
        }
    }
}