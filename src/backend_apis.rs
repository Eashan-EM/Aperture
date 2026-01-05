use serde::Deserialize;

/*
 * Struct holds parsed parameters from config.toml if [Wallhaven] exists in configuration
 */
#[derive(Deserialize, Clone)]
pub struct Wallhaven {
    api: String
}
