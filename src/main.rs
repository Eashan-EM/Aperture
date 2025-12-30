use std::fs::File;
use std::fs;
use std::io::Read;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::path::Path;
use serde::Deserialize;

#[derive(Deserialize)]
struct Config {
    save_folder: String,
    wallhaven_api: Option<String>
}

fn download_wallpaper(mut config_file: fs::File) {
    let mut file_contents = String::new();
    config_file.read_to_string(&mut file_contents).unwrap();
    
    let config = toml::from_str::<Config>(file_contents.as_str()).expect("Invalid values given in config.toml");
    println!("{}",config.save_folder);
    if config.wallhaven_api == None {
        println!("not");
    }
}

fn main() {
    if let Some(config_path) = dirs::config_dir() {
        let aperture_path_str = config_path.join("Aperture");
        let aperture_path = Path::new(&aperture_path_str);
        if aperture_path.is_dir() {
            let config_file_path = aperture_path_str.join("config.toml");
            match File::open(aperture_path_str.join("config.toml")) {
                Ok(file) => download_wallpaper(file),
                Err(error) => {
                    if error.kind() == ErrorKind::NotFound {
                        println!("File {} not found\n\tCreating a default file, populate it before running again", config_file_path.display());
                        
                        const DEFAULT_CONTENT: &str = "savedFolder = \nwallhavenApiKey = \n";
                        fs::write(config_file_path, DEFAULT_CONTENT).unwrap();
                    } else {
                        eprintln!("{}", error);
                    }
                }
            }
        } else {
            eprintln!("Cannot find {}", aperture_path_str.display());
        }
    } else {
        eprintln!("Cannot access config directory");
    }
}
