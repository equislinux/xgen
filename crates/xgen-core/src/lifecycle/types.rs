//! Lifecycle option and outcome types.

use crate::id::GenerationId;

#[derive(Clone, Debug)]
pub struct NewOptions {
    pub reason: String,
    pub label: String,
    pub force: bool,
}

impl NewOptions {
    pub fn new(reason: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            label: label.into(),
            force: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct NewOutcome {
    pub id: GenerationId,
    pub created: bool,
}

#[derive(Clone, Debug)]
pub struct RollbackOutcome {
    pub target: GenerationId,
    pub already_running: bool,
    pub safety: Option<GenerationId>,
}
