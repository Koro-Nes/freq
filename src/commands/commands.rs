use std::{os::windows::process::CommandExt, process::Command};

use crate::data::data::Entry;

pub struct CommandHandler {
    target: String,
    requires_args: bool,
    args: Vec<String>,
}

const CREATE_NEW_CONSOLE: u32 = 0x00000010;

fn powershell_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

impl CommandHandler {
    pub fn from_entry(entry: &Entry) -> Self {
        let target = entry.path.clone();
        let requires_args = match entry.has_args {
            None => false,
            Some(x) => x,
        };
        let args = Vec::new();

        Self {
            target,
            requires_args,
            args,
        }
    }

    pub fn requires_args(&self) -> bool {
        self.requires_args
    }

    pub fn with_args(mut self, args: Vec<String>) -> Self {
        self.args = args;
        self
    }

    pub fn execute(&self) -> std::io::Result<()> {
        let target = powershell_literal(&self.target);
        let args = self
            .args
            .iter()
            .map(|arg| powershell_literal(arg))
            .collect::<Vec<_>>()
            .join(", ");
        let script = format!(
            "$ErrorActionPreference = 'Stop'; \
             $target = {target}; \
             $targetArgs = @({args}); \
             if (Test-Path -LiteralPath $target -PathType Container) {{ \
                 Invoke-Item -LiteralPath $target \
             }} else {{ \
                 & $target @targetArgs \
             }}"
        );

        let script_dir = std::path::Path::new(&self.target)
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));

        Command::new("powershell")
            .current_dir(script_dir)
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command"])
            .arg(script)
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn()?;

        Ok(())
    }
}
