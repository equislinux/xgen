//! Human-facing progress sink.

/// Warnings must never be silently dropped by the CLI; tests can use a memory
/// reporter to assert on them.
pub trait Reporter {
    fn log(&self, message: &str);
    fn warn(&self, message: &str);
}

pub struct NoopReporter;

impl Reporter for NoopReporter {
    fn log(&self, _message: &str) {}
    fn warn(&self, _message: &str) {}
}
