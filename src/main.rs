use std::fs;
use std::io;
use std::path::PathBuf;
use serde::Deserialize;

#[derive(Deserialize)]
struct Config {
    save_folder: String,
    wallhaven_api: Option<String>
}

fn main() {
    if let Some(config_path) = dirs::config_dir() {
        println!("{}", config_path.display());
    } else {
        eprintln!("Cannot access config directory");
    }
}
