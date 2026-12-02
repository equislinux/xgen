use std::io::{IsTerminal, Write};

use xgen_core::Reporter;

pub struct ConsoleReporter {
    color: bool,
}

impl ConsoleReporter {
    pub fn new(no_color: bool) -> Self {
        let color =
            !no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stderr().is_terminal();
        Self { color }
    }

    fn styled(&self, code: &str, text: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    pub fn error(&self, message: &str) {
        eprintln!("{} {message}", self.styled("1;31", "[x gen!!]"));
        let _ = std::io::stderr().flush();
    }
}

impl Reporter for ConsoleReporter {
    fn log(&self, message: &str) {
        eprintln!("{} {message}", self.styled("1;36", "[x gen]"));
        let _ = std::io::stderr().flush();
    }

    fn warn(&self, message: &str) {
        eprintln!("{} {message}", self.styled("1;33", "[x gen!]"));
        let _ = std::io::stderr().flush();
    }
}
