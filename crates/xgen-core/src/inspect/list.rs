//! `xgen list`.

use crate::Engine;
use crate::error::Result;

use super::format::nonempty;

pub fn list(engine: &Engine) -> Result<String> {
    engine.check_state_readable()?;
    let current = engine.current();
    let running = engine.running_id()?;
    let mut output = String::new();
    output.push_str(&format!(
        "{:<6} {:<20} {:<12} {}\n",
        "ID", "CREATED", "REASON", "LABEL"
    ));
    let ids = engine.generation_ids()?;
    if ids.is_empty() {
        output.push_str("no generations\n");
        return Ok(output);
    }
    for id in ids {
        let manifest = engine.manifest(&id).unwrap_or_default();
        let mut markers = String::new();
        if current.as_ref() == Some(&id) {
            markers.push('*');
        }
        if running.as_ref() == Some(&id) {
            markers.push('r');
        }
        if engine.is_pinned(&id) {
            markers.push('p');
        }
        let mut display = id.to_string();
        if !markers.is_empty() {
            display.push(' ');
            display.push_str(&markers);
        }
        output.push_str(&format!(
            "{:<6} {:<20} {:<12} {}\n",
            display,
            nonempty(&manifest.created),
            nonempty(&manifest.reason),
            manifest.label
        ));
    }
    Ok(output)
}
