use krack_core::json::Json;
use krack_core::playlist::Playlist;
use krack_core::{Error, Result};
use krack_win::fileio::read_json;
use krack_win::paths;
use std::collections::BTreeSet;

pub fn load_playlists() -> Result<Vec<Playlist>> {
    let file = paths::data_directory()?.join("playlists.json");
    if !file.is_file() {
        return Ok(Vec::new());
    }
    let value = read_json(&file, 512 * 1024)?;
    let array = value
        .as_array()
        .ok_or_else(|| Error::new("Playlist limit"))?;
    if array.len() > 16 {
        return Err(Error::new("Playlist limit"));
    }
    let mut result = Vec::new();
    let mut ids = BTreeSet::new();
    for item in array {
        let playlist = Playlist::parse(item)?;
        if !ids.insert(playlist.id.clone()) {
            return Err(Error::new("Duplicate playlist ID"));
        }
        result.push(playlist);
    }
    Ok(result)
}

pub fn read_library() -> Result<Json> {
    let file = paths::data_directory()?
        .join("Library")
        .join("library.json");
    if !file.is_file() {
        return Ok(Json::array());
    }
    read_json(&file, 512 * 1024)
}
