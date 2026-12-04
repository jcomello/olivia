use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
pub struct Config {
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
