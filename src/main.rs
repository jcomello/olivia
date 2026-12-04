mod cli;
mod config_file;

use clap::Parser;
use cli::*;

fn main() {
    let cli = Cli::parse();

    let _ = match &cli.command {
        Commands::Init(args) => Cli::init_configs(args),
        Commands::Apply(args) => Cli::apply_configs(args),
    };
}
