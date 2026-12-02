//! Prune result type.

#[derive(Clone, Debug)]
pub struct PruneOutcome {
    pub lines: Vec<String>,
    pub removed: usize,
    pub dry_run: bool,
}
