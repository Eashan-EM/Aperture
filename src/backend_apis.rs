use serde::Deserialize;
use std::io::copy;
use std::fs::File;
use std::path::{Path, PathBuf};

use chrono::offset::Local;

/*
 * Struct holds parsed parameters from config.toml if [Wallhaven] exists in configuration
 */
#[derive(Deserialize, Clone)]
pub struct Wallhaven {
    api: String
}

fn generate_filename(website: &str, extension: &str, identifier: String) -> String {
    let now = Local::now();
    return format!(
        "{}_{}_{}.{}",
        now.format("%Y-%m-%d_%H-%M-%S"),
        website,
        identifier,
        extension
    );
}

pub fn download_wallhaven(value: Option<Wallhaven>, save_folder: &Path) -> Result<PathBuf, &str> {
    #[derive(Deserialize)]
    struct WallhavenSearchResponse {
        data: Vec<WallhavenDataResponse>
    }
    
    #[derive(Deserialize, Clone)]
    struct WallhavenDataResponse {
        id: String,
        path: String,
        file_type: String
    }   
    
    let base_url = String::from("https://wallhaven.cc/api/v1/");
    let search_url = base_url+"search?resolutions=1920x1080";
    
    let search_res = reqwest::blocking::get(search_url).unwrap();
    
    if ! search_res.status().is_success() {
        return Err("Could Not search wallhaven");
    }
        
    let json_body: WallhavenSearchResponse = search_res.json().unwrap();
        
    if json_body.data.len() > 0 {
        let chosen_wallpaper = json_body.data[0].clone();
        let mut get_res = reqwest::blocking::get(chosen_wallpaper.path.as_str()).unwrap();
        
        if get_res.status().is_success() {
            let file_name = generate_filename(
                "wallhaven", 
                match (chosen_wallpaper.file_type.as_str()) {
                    "image/jpeg" => "jpeg",
                    _ => "png",
                },
                chosen_wallpaper.id
            );
            
            let save_file = save_folder.join(file_name);
            println!("{}", save_file.display());
            let mut dest = File::create(save_file.clone()).unwrap();
            
            copy(&mut get_res, &mut dest).unwrap();
                
            return Ok(save_folder.join(save_file));
        } else {
            return Err("Could not get a response");
        }
    } else {
        return Err("No images found");
    }
}