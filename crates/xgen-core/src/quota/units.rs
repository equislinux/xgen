//! Quota limit syntax.

pub(super) fn valid_limit(value: &str) -> bool {
    let numeric_end = value
        .find(|character: char| !character.is_ascii_digit() && character != '.')
        .unwrap_or(value.len());
    let numeric = &value[..numeric_end];
    let suffix = &value[numeric_end..];
    if numeric.is_empty() {
        return false;
    }
    let mut pieces = numeric.split('.');
    let whole = pieces.next().unwrap_or("");
    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    if let Some(fraction) = pieces.next() {
        if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return false;
        }
    }
    if pieces.next().is_some() {
        return false;
    }
    if suffix.is_empty() {
        return true;
    }
    let mut chars = suffix.chars();
    let Some(unit) = chars.next() else {
        return true;
    };
    if !matches!(unit, 'K' | 'M' | 'G' | 'T' | 'P') {
        return false;
    }
    let rest: String = chars.collect();
    rest.is_empty() || rest == "B" || rest == "i" || rest == "iB"
}

#[cfg(test)]
#[path = "tests/units.rs"]
mod tests;
