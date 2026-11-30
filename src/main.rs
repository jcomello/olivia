use anyhow::anyhow;
use clap::{Args, Parser, Subcommand};
// use serde::{Deserialize, Serialize};
use indoc::indoc;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::Path;

// #[derive(Deserialize, Serialize, Debug)]
// struct Config {
//     title: String,
//     package_manager: PackageManager,
// }

// #[derive(Deserialize, Serialize, Debug)]
// struct PackageManager {
//     name: String,
//     packages: Vec<Package>,
// }

// #[derive(Deserialize, Serialize, Debug)]
// struct Package {
//     name: String,
//     version: String,
// }

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Init olivia with the packages file
    Init(InitArgs),
    // /// Apply all packages listed in configs file
    // Apply(ApplyArgs),
}

#[derive(Debug, Args)]
pub struct InitArgs {
    /// Config file path
    #[clap(name = "config_path")]
    #[arg(short, long)]
    pub config_path: Option<String>,
}

// #[derive(Debug, Args)]
// pub struct ApplyArgs {
//     /// Config file path
//     #[clap(name = "config_path")]
//     #[arg(short, long)]
//     pub config_path: Option<String>,
// }

impl Cli {
    pub fn init_configs(args: &InitArgs) -> Result<(), anyhow::Error> {
        match &args.config_path {
            Some(config_path) => {
                let config_file_path = format!("{config_path}/olivia");

                println!("{:?}", config_file_path);
                let _ = Self::setup_configs_file(config_file_path);
                Ok(())
            }
            None => match dirs::config_dir() {
                Some(config_dir) => {
                    let config_directory = config_dir
                        .into_os_string()
                        .into_string()
                        .expect("Something happeneds retrieving the config dir");

                    let config_file_path = format!("{config_directory}/olivia/config.toml");
                    let _ = Self::setup_configs_file(config_file_path);
                    Ok(())
                }
                None => Err(anyhow!("Please, name a path for configuration files")),
            },
        }
    }
    // pub fn apply_configs(args: &ApplyArgs) -> Result<(), anyhow::Error> {
    //     Ok(())
    // }

    fn setup_configs_file(path: String) -> Result<(), anyhow::Error> {
        let config_file_path = format!("{path}/config.toml");

        if let Some(parent) = Path::new(&config_file_path).parent() {
            fs::create_dir_all(parent)?;
        }

        let mut config_file = File::create(config_file_path)?;

        let config_content = indoc! {"
            title = \"Olivia Config\"

            [Zypper]
        "};
        config_file.write_all(config_content.as_bytes())?;

        Ok(())
    }
}

fn main() {
    let cli = Cli::parse();

    let _ = match &cli.command {
        Commands::Init(args) => Cli::init_configs(args),
        // Commands::Apply(args) => Cli::apply_configs(args),
    };
}
