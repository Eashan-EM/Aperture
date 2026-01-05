mod backend_apis;

use std::fs::File;
use std::fs;
use std::io::Read;
use std::io::ErrorKind;
use std::io::copy;
use std::path::PathBuf;
use std::path::Path;
use serde::Deserialize;
use std::process::Command;

/*
 * Structure holds information after config.toml is parsed
 */
#[derive(Deserialize)]
struct Config {
    save_folder: String,
    preferences: Vec<String>,
    wallhaven: Option<backend_apis::Wallhaven>
}

#[derive(Deserialize)]
struct SearchResponse {
    data: Vec<DataResponse>
}

#[derive(Deserialize)]
struct DataResponse {
    short_url: String,
    path: String,
}

fn download_wallhaven(value: Option<backend_apis::Wallhaven>, save_folder: &Path) -> Result<PathBuf, &str> {
    let base_url = String::from("https://wallhaven.cc/api/v1/");
    let search_url = base_url+"search?resolutions=1920x1080";
    
    let search_res = reqwest::blocking::get(search_url).unwrap();
    
    if search_res.status().is_success() {
        let json_body: SearchResponse = search_res.json().unwrap();
        
        if json_body.data.len() > 0 {
            let mut get_res = reqwest::blocking::get(json_body.data[0].path.as_str()).unwrap();
            
            if get_res.status().is_success() {
                let file_name = "0000.png";
                
                let mut dest = File::create(save_folder.join(file_name)).unwrap();
                
                copy(&mut get_res, &mut dest).unwrap();
                
                return Ok(save_folder.join(file_name));
            } else {
                return Err("Could not get a response");
            }
        } else {
            return Err("No images found");
        }
    } else {
        return Err("Could not search");
    }
}

fn apply_wallpaper(file_buf: PathBuf) {
    let hyprpaper = "/home/em/.config/hypr/hyprpaper.conf";
    
    let content = format!("preload = {}\nwallpaper = ,{}", file_buf.display(), file_buf.display());
    
    let _ = fs::write(hyprpaper, content);
    
    Command::new("hyprpaper").spawn().unwrap();
}

fn download_wallpaper(mut config_file: fs::File) {
    let mut file_contents = String::new();
    config_file.read_to_string(&mut file_contents).unwrap();
    
    let config = toml::from_str::<Config>(file_contents.as_str()).expect("Invalid values given in config.toml");
    
    let save_path = Path::new(config.save_folder.as_str());
    
    if ! save_path.is_dir() {
        eprintln!("Save Folder does not exist: {}", save_path.display());
        std::process::exit(1);
    }
    
    // Searcher through all backend and tries getting a wallpaper, if any one works, exits
    for backends in config.preferences.iter() {
        let out = match backends.as_str() {
            "wallhaven.cc" => download_wallhaven(config.wallhaven.clone(), save_path),
            _ => Err("Invalid Backend, use help to see supported backends")
        };    
        
        match out {
            Ok(file_buf) => {
                apply_wallpaper(file_buf)
            },
            Err(err) => eprintln!("{}", err),
        }
    }
}

fn main() {
    // Looks for OS config dir, e.g. ~/.config/
    let config_path: PathBuf = dirs::config_dir().expect("Could Not find config directory");
    let aperture_path = config_path.join("Aperture");
    let aperture_path_str = aperture_path.display();
    let aperture_path = Path::new(&aperture_path);
    
    // Creates config_path/Aperture if it does not exist
    if ! aperture_path.is_dir() {
        eprintln!("Directory does not exist: {}\nTrying to create new one", aperture_path_str);
        std::fs::create_dir(aperture_path).expect("Could not create Directory");
    }
    
    let config_file_path = aperture_path.join("config.toml");
    match File::open(aperture_path.join("config.toml")) {
        Ok(file) => download_wallpaper(file),
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                eprintln!("File {} not found\n\tCreating a default file, populate it before running again", config_file_path.display());
                        
                const DEFAULT_CONTENT: &str = "savedFolder = \n";
                fs::write(config_file_path, DEFAULT_CONTENT).unwrap();
            } else {
                eprintln!("{}", error);
            }
        }
    }
}
