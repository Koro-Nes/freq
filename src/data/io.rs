use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
};

use crate::data::data::{CommandHistoryItem, Entry};

pub struct ConfigIO {
    path_to_config: String,
    path_to_history: String,
}

impl ConfigIO {
    pub fn new(path: String) -> Self {
        let path_to_history = history_path_for(&path);
        Self {
            path_to_config: path,
            path_to_history,
        }
    }

    pub fn default() -> Self {
        let path_to_config = config_path_from_env();
        let path_to_history = history_path_for(&path_to_config);
        Self {
            path_to_config,
            path_to_history,
        }
    }

    pub fn read_entries(&self) -> std::io::Result<Vec<Entry>> {
        let mut file = match File::open(&self.path_to_config) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };

        let mut data = String::new();
        file.read_to_string(&mut data)?;
        if data.trim().is_empty() {
            return Ok(Vec::new());
        }

        let entries = serde_json::from_str(&data)?;
        Ok(entries)
    }

    pub fn open_or_create(&self) -> std::io::Result<File> {
        let file = match File::open(&self.path_to_config) {
            Ok(f) => f,
            Err(_) => File::create_new(&self.path_to_config)?,
        };
        Ok(file)
    }

    pub fn write_entries(&self, entries: &Vec<Entry>) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&self.path_to_config)?;
        let json = serde_json::to_string_pretty(entries).unwrap();
        write!(file, "{}", json)?;
        Ok(())
    }

    pub fn read_history(&self) -> std::io::Result<Vec<CommandHistoryItem>> {
        let mut file = match File::open(&self.path_to_history) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };

        let mut data = String::new();
        file.read_to_string(&mut data)?;
        if data.trim().is_empty() {
            return Ok(Vec::new());
        }

        let history = serde_json::from_str(&data)?;
        Ok(history)
    }

    pub fn write_history(&self, history: &Vec<CommandHistoryItem>) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&self.path_to_history)?;
        let json = serde_json::to_string_pretty(history).unwrap();
        write!(file, "{}", json)?;
        Ok(())
    }
}

fn history_path_for(config_path: &str) -> String {
    if config_path.is_empty() {
        String::new()
    } else {
        format!("{config_path}_history")
    }
}

fn config_path_from_env() -> String {
    match std::env::var("FREQ_CONFIG_PATH") {
        Ok(p) => p,
        Err(_) => String::from("./.freq"),
    }
}
