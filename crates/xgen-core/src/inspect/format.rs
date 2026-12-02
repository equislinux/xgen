//! Small display helpers.

pub(super) fn nonempty(value: &str) -> &str {
    if value.is_empty() { "?" } else { value }
}
