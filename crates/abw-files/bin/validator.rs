use abw_files::{MapDefinition, UnitDefinition};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about, long_about=None)]
struct Cli {
    #[command(subcommand)]
    command: CliCommand,
}

#[derive(Subcommand)]
enum CliCommand {
    Unit { file: String },
    Map { file: String },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        CliCommand::Unit { file } => {
            let file_contents = std::fs::read_to_string(file).expect("Loading file");
            let _ = UnitDefinition::parse(file_contents.as_str()).expect("Loading correctly");
        }
        CliCommand::Map { file } => {
            let file_contents = std::fs::read_to_string(file).expect("Loading file");
            let _ = MapDefinition::parse(&file_contents.as_str()).expect("Map parsing error");
        }
    }
}
