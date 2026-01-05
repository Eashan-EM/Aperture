use serde::Deserialize;
use std::io::copy;
use std::fs::File;
use std::path::{Path, PathBuf};

/*
 * Struct holds parsed parameters from config.toml if [Wallhaven] exists in configuration
 */
#[derive(Deserialize, Clone)]
pub struct Wallhaven {
    api: String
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

pub fn download_wallhaven(value: Option<Wallhaven>, save_folder: &Path) -> Result<PathBuf, &str> {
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