//! System plan output.

use std::path::Path;

use crate::Engine;
use crate::error::{Result, XgenError};

use super::current::{
    current_hostname, current_locale, current_theme, current_timezone, enabled_services,
    installed_packages,
};
use super::model::load;

pub fn plan(engine: &Engine, file: &Path) -> Result<String> {
    if !file.is_file() {
        return Err(XgenError::msg(format!(
            "system file not found: {}",
            file.display()
        )));
    }
    let system = load(file)?;
    let mut output = format!("plan for {}:\n", file.display());

    if let Some(want) = &system.system.hostname {
        let current = current_hostname(engine);
        if &current != want {
            output.push_str(&format!(
                "  set hostname: {} -> {want}\n",
                if current.is_empty() { "none" } else { &current }
            ));
        }
    }
    if let Some(want) = &system.system.timezone {
        let current = current_timezone(engine);
        if &current != want {
            output.push_str(&format!(
                "  set timezone: {} -> {want}\n",
                if current.is_empty() { "none" } else { &current }
            ));
        }
    }
    if let Some(want) = &system.system.locale {
        let current = current_locale(engine);
        if &current != want {
            output.push_str(&format!(
                "  set locale: {} -> {want}\n",
                if current.is_empty() { "none" } else { &current }
            ));
        }
    }

    if !system.packages.explicit.is_empty() {
        let installed = installed_packages(engine)?;
        for name in &system.packages.explicit {
            if !installed.contains(name) {
                output.push_str(&format!("  install package: {name}\n"));
            }
        }
        if system.packages.prune {
            for name in &installed {
                if !system.packages.explicit.contains(name) {
                    output.push_str(&format!("  remove package: {name}\n"));
                }
            }
        } else {
            let extra = installed
                .iter()
                .filter(|name| !system.packages.explicit.contains(name))
                .count();
            if extra > 0 {
                output.push_str(&format!(
                    "  info: {extra} installed package(s) outside the declaration (kept; set packages.prune=true to remove)\n"
                ));
            }
        }
    }

    if !system.services.enable.is_empty() {
        let enabled = enabled_services(engine)?;
        for name in &system.services.enable {
            if !enabled.contains(name) {
                output.push_str(&format!("  enable service: {name}\n"));
            }
        }
    }

    if let Some(want) = &system.theme.name {
        let current = current_theme(engine);
        if &current != want {
            output.push_str(&format!(
                "  set theme: {} -> {want}\n",
                if current.is_empty() { "none" } else { &current }
            ));
        }
    }

    output.push_str("  plan: nothing applied\n");
    Ok(output)
}
