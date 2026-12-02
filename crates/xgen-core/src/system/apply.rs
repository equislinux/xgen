//! System apply implementation.

use std::path::Path;

use crate::Engine;
use crate::Reporter;
use crate::error::{Result, XgenError};
use crate::lifecycle::{self, NewOptions};
use crate::util;

use super::current::{
    current_hostname, current_locale, current_theme, current_timezone, enabled_services,
    installed_packages,
};
use super::model::load;
use super::pkg::{install_packages, remove_packages};
use super::plan::plan;
use super::validate::{valid_hostname, valid_locale, valid_timezone};

pub fn apply(
    engine: &Engine,
    file: &Path,
    dry_run: bool,
    reporter: &dyn Reporter,
) -> Result<String> {
    let mut output = plan(engine, file)?;
    if dry_run || engine.config().dry_run {
        output.push_str("apply: dry-run, nothing executed\n");
        return Ok(output);
    }
    let system = load(file)?;

    if let Some(want) = &system.system.hostname {
        apply_hostname(engine, want, &mut output)?;
    }
    if let Some(want) = &system.system.timezone {
        apply_timezone(engine, want, &mut output)?;
    }
    if let Some(want) = &system.system.locale {
        apply_locale(engine, want, &mut output)?;
    }
    apply_packages(engine, &system.packages, &mut output)?;
    apply_services(engine, &system.services, &mut output)?;
    apply_theme(engine, &system.theme, &mut output, reporter)?;

    let _ = lifecycle::maybe_new(engine, &NewOptions::new("apply", "system.toml"), reporter);
    output.push_str("apply: done\n");
    Ok(output)
}

fn apply_hostname(engine: &Engine, want: &str, output: &mut String) -> Result<()> {
    if current_hostname(engine) == want {
        return Ok(());
    }
    if !valid_hostname(want) {
        return Err(XgenError::msg(format!("invalid hostname: {want}")));
    }
    if util::command_exists("hostnamectl") && Path::new("/run/systemd/system").is_dir() {
        util::run_privileged("hostnamectl", &util::os_args(["set-hostname", want]))?;
    } else {
        util::run_privileged_with_input(
            "tee",
            &util::os_args(["/etc/hostname"]),
            format!("{want}\n").as_bytes(),
        )?;
    }
    output.push_str(&format!("  hostname -> {want}\n"));
    Ok(())
}

fn apply_timezone(engine: &Engine, want: &str, output: &mut String) -> Result<()> {
    if current_timezone(engine) == want {
        return Ok(());
    }
    if !valid_timezone(want) {
        return Err(XgenError::msg(format!("invalid timezone: {want}")));
    }
    let target = format!("/usr/share/zoneinfo/{want}");
    util::run_privileged(
        "ln",
        &util::os_args(["-sf", target.as_str(), "/etc/localtime"]),
    )?;
    output.push_str(&format!("  timezone -> {want}\n"));
    Ok(())
}

fn apply_locale(engine: &Engine, want: &str, output: &mut String) -> Result<()> {
    if current_locale(engine) == want {
        return Ok(());
    }
    if !valid_locale(want) {
        return Err(XgenError::msg(format!("invalid locale: {want}")));
    }
    if util::command_exists("localectl") && Path::new("/run/systemd/system").is_dir() {
        let value = format!("LANG={want}");
        util::run_privileged("localectl", &util::os_args(["set-locale", value.as_str()]))?;
    } else {
        util::run_privileged_with_input(
            "tee",
            &util::os_args(["/etc/locale.conf"]),
            format!("LANG={want}\n").as_bytes(),
        )?;
    }
    let _ = util::run_privileged("locale-gen", &[]);
    output.push_str(&format!("  locale -> {want}\n"));
    Ok(())
}

fn apply_packages(
    engine: &Engine,
    packages: &super::model::PackagesSection,
    output: &mut String,
) -> Result<()> {
    if packages.explicit.is_empty() {
        return Ok(());
    }
    let installed = installed_packages(engine)?;
    let missing: Vec<String> = packages
        .explicit
        .iter()
        .filter(|name| !installed.contains(*name))
        .cloned()
        .collect();
    let extras: Vec<String> = if packages.prune {
        installed
            .iter()
            .filter(|name| !packages.explicit.contains(name))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    if !missing.is_empty() {
        install_packages(engine, &missing)?;
        output.push_str(&format!("  installed: {}\n", missing.join(" ")));
    }
    if !extras.is_empty() {
        remove_packages(engine, &extras)?;
        output.push_str(&format!("  removed: {}\n", extras.join(" ")));
    }
    Ok(())
}

fn apply_services(
    engine: &Engine,
    services: &super::model::ServicesSection,
    output: &mut String,
) -> Result<()> {
    if services.enable.is_empty() {
        return Ok(());
    }
    let enabled = enabled_services(engine)?;
    for name in &services.enable {
        if !enabled.contains(name) {
            let _ = util::run_privileged("systemctl", &util::os_args(["enable", name]));
            output.push_str(&format!("  enabled service: {name}\n"));
        }
    }
    Ok(())
}

fn apply_theme(
    engine: &Engine,
    theme: &super::model::ThemeSection,
    output: &mut String,
    reporter: &dyn Reporter,
) -> Result<()> {
    let Some(want) = &theme.name else {
        return Ok(());
    };
    if current_theme(engine) == *want {
        return Ok(());
    }
    let script = engine
        .config()
        .x_bin
        .as_ref()
        .map(|x_bin| x_bin.join("x-theme-set.sh"))
        .filter(|script| script.is_file());
    let Some(script) = script else {
        reporter.warn(&format!(
            "theme '{want}' not applied (x-theme-set.sh not found)"
        ));
        return Ok(());
    };
    run_as_user(
        "bash",
        &[script.to_string_lossy().into_owned(), want.clone()],
    )?;
    output.push_str(&format!("  theme -> {want}\n"));
    Ok(())
}

fn run_as_user(program: &str, args: &[String]) -> Result<()> {
    if util::is_root() {
        if let Ok(user) = std::env::var("SUDO_USER") {
            if !user.is_empty() {
                let mut full = util::os_args(["-u", user.as_str(), "--", program]);
                full.extend(args.iter().map(std::ffi::OsString::from));
                util::run_checked("runuser", &full)?;
                return Ok(());
            }
        }
    }
    let args = args
        .iter()
        .map(std::ffi::OsString::from)
        .collect::<Vec<_>>();
    util::run_checked(program, &args)?;
    Ok(())
}
