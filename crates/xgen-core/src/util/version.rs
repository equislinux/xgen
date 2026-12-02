//! Version ordering for kernel release selection.

use std::cmp::Ordering;

pub fn version_cmp(left: &str, right: &str) -> Ordering {
    let left_bytes = left.as_bytes();
    let right_bytes = right.as_bytes();
    let mut i = 0;
    let mut j = 0;
    while i < left_bytes.len() && j < right_bytes.len() {
        if left_bytes[i].is_ascii_digit() && right_bytes[j].is_ascii_digit() {
            let left_start = i;
            let right_start = j;
            while i < left_bytes.len() && left_bytes[i].is_ascii_digit() {
                i += 1;
            }
            while j < right_bytes.len() && right_bytes[j].is_ascii_digit() {
                j += 1;
            }
            let left_digits = &left_bytes[left_start..i];
            let right_digits = &right_bytes[right_start..j];
            let left_trim = trim_zeros(left_digits);
            let right_trim = trim_zeros(right_digits);
            let ordering = left_trim
                .len()
                .cmp(&right_trim.len())
                .then_with(|| left_trim.cmp(right_trim));
            if ordering != Ordering::Equal {
                return ordering;
            }
            continue;
        }
        let ordering = left_bytes[i].cmp(&right_bytes[j]);
        if ordering != Ordering::Equal {
            return ordering;
        }
        i += 1;
        j += 1;
    }
    left_bytes.len().cmp(&right_bytes.len())
}

fn trim_zeros(bytes: &[u8]) -> &[u8] {
    let mut start = 0;
    while start + 1 < bytes.len() && bytes[start] == b'0' {
        start += 1;
    }
    &bytes[start..]
}

#[cfg(test)]
#[path = "tests/version.rs"]
mod tests;
