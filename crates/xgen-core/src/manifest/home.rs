//! Manifest schema 1 for home generations.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HomeManifest {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub home: String,
    #[serde(default)]
    pub include: String,
    #[serde(default)]
    pub paths: u64,
    #[serde(default)]
    pub sha256: String,
}
