use anyhow::anyhow;
use clap::{Args, Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;

#[derive(Deserialize, Serialize, Debug)]
struct Config {
    title: String,
    package_manager: PackageManager,
}

#[derive(Deserialize, Serialize, Debug)]
struct PackageManager {
    name: String,
    packages: Vec<Package>,
}

#[derive(Deserialize, Serialize, Debug)]
struct Package {
    name: String,
    version: String,
}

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
// pub struct ApplyArgs {}

impl Cli {
    pub fn init_configs(args: &InitArgs) -> Result<(), anyhow::Error> {
        match &args.config_path {
            Some(config_path) => {
                let _ = Self::setup_configs_file(config_path.to_string());
                Ok(())
            }
            None => match dirs::config_dir() {
                Some(config_dir) => {
                    let config_path = config_dir
                        .into_os_string()
                        .into_string()
                        .expect("Something happeneds retrieving the config dir");
                    let _ = Self::setup_configs_file(config_path);
                    Ok(())
                }
                None => Err(anyhow!("Please, name a path for configuration files")),
            },
        }
    }

    fn setup_configs_file(path: String) -> Result<(), anyhow::Error> {
        let config_file_path = format!("{path}/olivia_config.toml");
        let mut config_file = File::create(config_file_path)?;

        let config = Config {
            title: String::from("Olivia Config"),
            package_manager: PackageManager {
                name: String::from("Zypper"),
                packages: vec![],
            },
        };
        let file_content = toml::to_string_pretty(&config)?;

        let _ = config_file.write_all(file_content.as_bytes())?;

        Ok(())
    }
}

fn main() {
    let cli = Cli::parse();

    let _ = match &cli.command {
        Commands::Init(args) => Cli::init_configs(args),
    };
}
