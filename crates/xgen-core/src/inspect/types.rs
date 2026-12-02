//! Inspection result types.

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct StatusJson {
    pub schema: u32,
    pub backend: String,
    pub running: String,
    #[serde(rename = "default")]
    pub default_id: String,
    pub pending: Option<String>,
    pub created: String,
    pub reason: String,
    pub label: String,
    pub snapshot: String,
    pub snapshots: u64,
    pub entries: u64,
    pub drift: bool,
}

#[derive(Clone, Debug)]
pub struct VerifyReport {
    pub text: String,
    pub drift: usize,
}
