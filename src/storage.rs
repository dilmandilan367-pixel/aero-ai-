use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub model: String,
    pub image: Option<String>,
}
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Chat {
    pub id: u64,
    pub title: String,
    pub pinned: bool,
    pub messages: Vec<Message>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub setup_complete: bool,
    pub model: String,
    pub base_url: String,
    pub prompt: String,
    pub temperature: f32,
    pub speak: bool,
    pub voice: String,
    pub speech_rate: i32,
    pub reduced_motion: bool,
    pub chats: Vec<Chat>,
}
impl Default for Settings {
    fn default() -> Self {
        Self { setup_complete: false, model: String::new(),
            base_url: "https://api.tokenrouter.io/v1".into(), prompt: String::new(),
            temperature: 0.7, speak: false, voice: String::new(), speech_rate: 0,
            reduced_motion: false, chats: Vec::new() }
    }
}
fn location() -> Option<PathBuf> {
    ProjectDirs::from("ai", "AERO", "AERO AI").map(|p| p.data_local_dir().join("workspace.json"))
}
pub fn load() -> Settings {
    location().and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
pub fn save(data: &Settings) -> Result<(), String> {
    let path = location().ok_or("Application data directory unavailable")?;
    fs::create_dir_all(path.parent().ok_or("Invalid data path")?).map_err(|e| e.to_string())?;
    fs::write(path, serde_json::to_vec_pretty(data).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}
pub fn get_key() -> String {
    #[cfg(windows)]
    if let Ok(entry) = keyring::Entry::new("AERO AI", "TokenRouter") {
        if let Ok(key) = entry.get_password() { return key; }
    }
    std::env::var("TOKENROUTER_API_KEY").unwrap_or_default()
}
pub fn save_key(key: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        let entry = keyring::Entry::new("AERO AI", "TokenRouter").map_err(|e| e.to_string())?;
        entry.set_password(key).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    { let _ = key; Err("Use TOKENROUTER_API_KEY on this platform.".into()) }
}
