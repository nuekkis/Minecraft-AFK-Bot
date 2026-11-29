use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotConfig {
    #[serde(rename = "serverHost")]
    pub server_host: String,

    #[serde(rename = "serverPort")]
    pub server_port: u16,

    #[serde(rename = "botUsername")]
    pub bot_username: String,

    #[serde(rename = "botChunk")]
    pub bot_chunk: u8,

    #[serde(rename = "nightSleepEnabled", default = "default_true")]
    pub night_sleep_enabled: bool,

    #[serde(rename = "antiAfkEnabled", default = "default_true")]
    pub anti_afk_enabled: bool,

    #[serde(rename = "autoReconnect", default = "default_true")]
    pub auto_reconnect: bool,

    #[serde(rename = "timeZone", default = "default_timezone")]
    pub time_zone: String,

    #[serde(rename = "useMinecraftFont", default)]
    pub use_minecraft_font: bool,

    #[serde(rename = "relogEnabled", default)]
    pub relog_enabled: bool,

    #[serde(rename = "relogIntervalHours", default = "default_relog_hours")]
    pub relog_interval_hours: f64,
}

fn default_relog_hours() -> f64 {
    1.0
}

fn default_true() -> bool {
    true
}

fn default_timezone() -> String {
    "Europe/Istanbul".to_string()
}

impl Default for BotConfig {
    fn default() -> Self {
        Self {
            server_host: "example.aternos.me".to_string(),
            server_port: 25565,
            bot_username: "MyBot".to_string(),
            bot_chunk: 2,
            night_sleep_enabled: false,
            anti_afk_enabled: true,
            auto_reconnect: true,
            time_zone: default_timezone(),
            use_minecraft_font: false,
            relog_enabled: false,
            relog_interval_hours: 1.0,
        }
    }
}

/// Finds the Minecraft-AFK-Bot repository root containing `bot.js`.
pub fn find_bot_root() -> PathBuf {
    // 1. Check current working directory and ancestors
    if let Ok(cwd) = std::env::current_dir() {
        for dir in cwd.ancestors() {
            if dir.join("bot.js").is_file() {
                return dir.to_path_buf();
            }
        }
    }

    // 2. Check executable directory and ancestors (e.g. ui/target/release/ -> repo root)
    if let Ok(exe) = std::env::current_exe() {
        for dir in exe.ancestors() {
            if dir.join("bot.js").is_file() {
                return dir.to_path_buf();
            }
        }
    }

    // 3. Fallback to compile-time repo root (allows running standalone .exe from Desktop)
    let build_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf);
    if let Some(root) = build_root {
        if root.join("bot.js").is_file() {
            return root;
        }
    }

    // Fallback to current directory
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn config_path(bot_root: &Path) -> PathBuf {
    bot_root.join("config.json")
}

pub fn load_config(bot_root: &Path) -> Result<BotConfig, String> {
    let path = config_path(bot_root);
    if !path.is_file() {
        return Ok(BotConfig::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("config.json okunamadı: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("config.json ayrıştırılamadı: {e}"))
}

pub fn save_config(bot_root: &Path, cfg: &BotConfig) -> Result<(), String> {
    let path = config_path(bot_root);
    let pretty =
        serde_json::to_string_pretty(cfg).map_err(|e| format!("JSON oluşturulamadı: {e}"))?;
    fs::write(&path, format!("{pretty}\n")).map_err(|e| format!("config.json yazılamadı: {e}"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerProfile {
    pub name: String,
    pub config: BotConfig,
}

fn profiles_path(bot_root: &Path) -> PathBuf {
    bot_root.join("profiles.json")
}

pub fn load_profiles(bot_root: &Path, fallback: &BotConfig) -> Vec<ServerProfile> {
    let path = profiles_path(bot_root);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(list) = serde_json::from_str::<Vec<ServerProfile>>(&raw) {
            if !list.is_empty() {
                return list;
            }
        }
    }
    vec![ServerProfile {
        name: format!("{} ({})", fallback.bot_username, fallback.server_host),
        config: fallback.clone(),
    }]
}

pub fn save_profiles(bot_root: &Path, profiles: &[ServerProfile]) -> Result<(), String> {
    let path = profiles_path(bot_root);
    let pretty =
        serde_json::to_string_pretty(profiles).map_err(|e| format!("Profil JSON hatası: {e}"))?;
    fs::write(&path, format!("{pretty}\n")).map_err(|e| format!("profiles.json yazılamadı: {e}"))
}
