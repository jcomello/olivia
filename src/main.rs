use anyhow::anyhow;
use clap::{Args, Parser, Subcommand};
use indoc::indoc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Deserialize)]
struct Config {
    #[serde(rename = "Olivia")]
    olivia: Olivia,
    packages: BTreeMap<String, Package>,
}

#[derive(Debug, Deserialize)]
struct Olivia {
    title: String,
}

#[derive(Debug, Deserialize)]
struct Package {
    package_manager: String,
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
    /// Apply all packages listed in config file
    Apply(ApplyArgs),
}

#[derive(Debug, Args)]
pub struct InitArgs {
    /// Config file path
    #[clap(name = "config_path")]
    #[arg(short, long)]
    pub config_path: Option<String>,
}

#[derive(Debug, Args)]
pub struct ApplyArgs {
    /// Config file path
    #[clap(name = "config_file_path")]
    #[arg(short, long)]
    pub config_file_path: Option<String>,
}

impl Cli {
    pub fn init_configs(args: &InitArgs) -> Result<(), anyhow::Error> {
        let config_path = Self::get_config_path(args)?;

        println!("Config files saved at: {}", config_path);

        Self::setup_configs_file(config_path)
    }

    pub fn apply_configs(args: &ApplyArgs) -> Result<(), anyhow::Error> {
        let config_path = match &args.config_file_path {
            Some(path) => path.to_string(),
            None => {
                let default_dir = &Self::get_default_config_file_dir()?;

                format!("{default_dir}/config.toml")
            }
        };
        let contents = fs::read_to_string(config_path).unwrap();

        let config: Config = toml::from_str(&contents)?;

        // let status = Command::new("sudo")
        //     .arg("zypper")
        //     .arg("in")
        //     .arg("package1 package2")
        //     .status()
        //     .expect("failed install packages");

        Ok(())
    }

    fn get_default_config_file_dir() -> Result<String, anyhow::Error> {
        match dirs::config_dir() {
            Some(config_dir) => {
                let config_directory = config_dir
                    .into_os_string()
                    .into_string()
                    .expect("Something happeneds retrieving the config dir");

                Ok(format!("{config_directory}/olivia/"))
            }
            None => Err(anyhow!("Please, name a path for configuration files")),
        }
    }

    fn get_config_path(args: &InitArgs) -> Result<String, anyhow::Error> {
        let config_directory_path = match &args.config_path {
            Some(path) => format!("{path}/olivia/"),
            None => Self::get_default_config_file_dir()?,
        };
        Ok(format!("{config_directory_path}config.toml"))
    }

    fn setup_configs_file(path: String) -> Result<(), anyhow::Error> {
        if let Some(parent) = Path::new(&path).parent() {
            fs::create_dir_all(parent)?;
        }

        let mut config_file = File::create(path)?;

        let config_content = indoc! {"
            [Olivia]

            title = \"Olivia Config\"

            [packages]
        "};
        config_file.write_all(config_content.as_bytes())?;

        Ok(())
    }
}

fn main() {
    let cli = Cli::parse();

    let _ = match &cli.command {
        Commands::Init(args) => Cli::init_configs(args),
        Commands::Apply(args) => Cli::apply_configs(args),
    };
}
