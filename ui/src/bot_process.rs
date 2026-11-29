use chrono::Local;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotState {
    Offline,
    Starting,
    Online,
    Resting,
    Sleeping,
    Reconnecting,
    Error,
}

impl BotState {
    pub fn label(self) -> &'static str {
        match self {
            BotState::Offline => "ÇEVRİMDIŞI",
            BotState::Starting => "BAĞLANIYOR...",
            BotState::Online => "AKTİF • AFK",
            BotState::Resting => "MOLA VERDİ",
            BotState::Sleeping => "GECE UYKUSU",
            BotState::Reconnecting => "YENİDEN BAĞLANIYOR",
            BotState::Error => "HATA",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SharedBotTelemetry {
    pub state: BotState,
    pub started_at: Option<Instant>,
    pub protocol_info: String,
    pub position_info: String,
    pub health: Option<u8>,
    pub food: Option<u8>,
    pub ping_status: String,
    pub ping_ok: Option<bool>,
    pub reconnect_count: u32,
    pub logs: Vec<String>,
    pub dirty: bool,
}

impl Default for SharedBotTelemetry {
    fn default() -> Self {
        Self {
            state: BotState::Offline,
            started_at: None,
            protocol_info: "Bekleniyor".to_string(),
            position_info: "—".to_string(),
            health: None,
            food: None,
            ping_status: "Test edilmedi".to_string(),
            ping_ok: None,
            reconnect_count: 0,
            logs: vec![format!(
                "[{}] ⛏️ Nue McBot hazır.",
                Local::now().format("%H:%M:%S")
            )],
            dirty: true,
        }
    }
}

pub struct BotManager {
    pub bot_root: PathBuf,
    child: Mutex<Option<Child>>,
    stdin: Mutex<Option<ChildStdin>>,
    pub telemetry: Arc<Mutex<SharedBotTelemetry>>,
}

impl BotManager {
    pub fn new(bot_root: PathBuf) -> Self {
        Self {
            bot_root,
            child: Mutex::new(None),
            stdin: Mutex::new(None),
            telemetry: Arc::new(Mutex::new(SharedBotTelemetry::default())),
        }
    }

    pub fn is_running(&self) -> bool {
        let mut guard = self.child.lock().unwrap();
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(None) => true,
                Ok(Some(_)) | Err(_) => {
                    *guard = None;
                    *self.stdin.lock().unwrap() = None;
                    false
                }
            }
        } else {
            false
        }
    }

    pub fn push_log(&self, line: &str) {
        let mut t = self.telemetry.lock().unwrap();
        let ts = Local::now().format("%H:%M:%S");
        t.logs.push(format!("[{ts}] {line}"));
        if t.logs.len() > 300 {
            let drain = t.logs.len() - 300;
            t.logs.drain(0..drain);
        }
        t.dirty = true;
    }

    pub fn clear_logs(&self) {
        let mut t = self.telemetry.lock().unwrap();
        t.logs.clear();
        t.dirty = true;
    }

    pub fn copy_logs_to_clipboard(&self) {
        let text = {
            let t = self.telemetry.lock().unwrap();
            t.logs.join("\r\n")
        };
        if let Ok(mut child) = Command::new("clip.exe")
            .stdin(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
        {
            if let Some(mut s) = child.stdin.take() {
                let _ = s.write_all(text.as_bytes());
            }
            let _ = child.wait();
            self.push_log("📋 Konsol logları panoya kopyalandı.");
        }
    }

    pub fn has_node_modules(&self) -> bool {
        self.bot_root.join("node_modules").join("mineflayer").exists()
    }

    pub fn send_chat(&self, message: &str) -> Result<(), String> {
        let msg = message.trim();
        if msg.is_empty() {
            return Ok(());
        }
        let mut guard = self.stdin.lock().unwrap();
        if let Some(stdin) = guard.as_mut() {
            writeln!(stdin, "{msg}").map_err(|e| format!("Gönderilemedi: {e}"))?;
            let _ = stdin.flush();
            Ok(())
        } else {
            Err("Bot çalışmıyor. Önce botu başlatın.".to_string())
        }
    }

    pub fn ping_server(&self, host: String, port: u16) {
        let telemetry = Arc::clone(&self.telemetry);
        {
            let mut t = telemetry.lock().unwrap();
            t.ping_status = "Kontrol ediliyor...".to_string();
            t.ping_ok = None;
            t.dirty = true;
        }

        thread::spawn(move || {
            let start = Instant::now();
            let addr_str = format!("{host}:{port}");
            let result = addr_str
                .to_socket_addrs()
                .ok()
                .and_then(|mut it| it.next())
                .ok_or_else(|| "DNS çözülemedi".to_string())
                .and_then(|sock| {
                    TcpStream::connect_timeout(&sock, Duration::from_secs(3))
                        .map(|_| start.elapsed().as_millis())
                        .map_err(|_| "Erişilemiyor / Kapalı".to_string())
                });

            let mut t = telemetry.lock().unwrap();
            let ts = Local::now().format("%H:%M:%S");
            match result {
                Ok(ms) => {
                    t.ping_status = format!("Açık ({ms} ms)");
                    t.ping_ok = Some(true);
                    t.logs.push(format!("[{ts}] 🟢 Sunucu erişilebilir: {addr_str} ({ms} ms)"));
                }
                Err(reason) => {
                    t.ping_status = reason.clone();
                    t.ping_ok = Some(false);
                    t.logs.push(format!("[{ts}] 🔴 Ping başarısız ({addr_str}): {reason}"));
                }
            }
            t.dirty = true;
        });
    }

    pub fn start(&self) -> Result<(), String> {
        if self.is_running() {
            return Err("Bot zaten çalışıyor.".to_string());
        }

        if !self.has_node_modules() {
            self.push_log("⚠️ node_modules/mineflayer bulunamadı! Önce '📦 Kur' butonuna basın.");
            return Err("mineflayer paketi kurulu değil.".to_string());
        }

        let mut cmd = Command::new("node");
        cmd.arg("bot.js")
            .current_dir(&self.bot_root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Node.js başlatılamadı (node PATH'te mi?): {e}"))?;

        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        {
            *self.child.lock().unwrap() = Some(child);
            *self.stdin.lock().unwrap() = stdin;
        }

        {
            let mut t = self.telemetry.lock().unwrap();
            t.state = BotState::Starting;
            t.started_at = Some(Instant::now());
            t.reconnect_count = 0;
            t.health = None;
            t.food = None;
            t.protocol_info = "Bağlanıyor...".to_string();
            t.position_info = "—".to_string();
            let ts = Local::now().format("%H:%M:%S");
            t.logs.push(format!("[{ts}] 🚀 Bot başlatıldı (node bot.js)..."));
            t.dirty = true;
        }

        if let Some(out) = stdout {
            let telemetry = Arc::clone(&self.telemetry);
            thread::spawn(move || {
                let reader = BufReader::new(out);
                for line in reader.lines().map_while(Result::ok) {
                    handle_output_line(&telemetry, &line, false);
                }
                let mut t = telemetry.lock().unwrap();
                if t.state != BotState::Offline {
                    t.state = BotState::Offline;
                    t.started_at = None;
                    t.health = None;
                    t.food = None;
                    let ts = Local::now().format("%H:%M:%S");
                    t.logs.push(format!("[{ts}] ⏹️ Bot süreci sonlandı."));
                    t.dirty = true;
                }
            });
        }

        if let Some(err) = stderr {
            let telemetry = Arc::clone(&self.telemetry);
            thread::spawn(move || {
                let reader = BufReader::new(err);
                for line in reader.lines().map_while(Result::ok) {
                    handle_output_line(&telemetry, &line, true);
                }
            });
        }

        Ok(())
    }

    pub fn stop(&self) {
        *self.stdin.lock().unwrap() = None;
        let mut guard = self.child.lock().unwrap();
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let mut t = self.telemetry.lock().unwrap();
        t.state = BotState::Offline;
        t.started_at = None;
        t.health = None;
        t.food = None;
        let ts = Local::now().format("%H:%M:%S");
        t.logs.push(format!("[{ts}] 🛑 Bot durduruldu."));
        t.dirty = true;
    }

    pub fn restart(&self) -> Result<(), String> {
        if self.is_running() {
            self.stop();
        }
        self.start()
    }

    pub fn install_dependencies(&self) {
        let root = self.bot_root.clone();
        let telemetry = Arc::clone(&self.telemetry);
        self.push_log("📦 npm install başlatılıyor...");

        thread::spawn(move || {
            let output = Command::new("cmd")
                .args(["/C", "npm", "install"])
                .current_dir(&root)
                .creation_flags(CREATE_NO_WINDOW)
                .output();

            let mut t = telemetry.lock().unwrap();
            let ts = Local::now().format("%H:%M:%S");
            match output {
                Ok(out) if out.status.success() => {
                    t.logs.push(format!("[{ts}] ✅ npm install tamamlandı!"));
                }
                Ok(out) => {
                    let err_txt = String::from_utf8_lossy(&out.stderr);
                    t.logs.push(format!(
                        "[{ts}] ❌ npm install başarısız: {}",
                        err_txt.lines().next().unwrap_or("Bilinmeyen hata")
                    ));
                }
                Err(e) => {
                    t.logs.push(format!("[{ts}] ❌ npm çalıştırılamadı: {e}"));
                }
            }
            t.dirty = true;
        });
    }
}

impl Drop for BotManager {
    fn drop(&mut self) {
        self.stop();
    }
}

fn handle_output_line(telemetry: &Arc<Mutex<SharedBotTelemetry>>, line: &str, is_err: bool) {
    let mut t = telemetry.lock().unwrap();

    // Parse internal [hud] line without spamming console
    if let Some(rest) = line.strip_prefix("[hud] ") {
        for part in rest.split_whitespace() {
            if let Some(v) = part.strip_prefix("health=") {
                t.health = v.parse::<u8>().ok();
            } else if let Some(v) = part.strip_prefix("food=") {
                t.food = v.parse::<u8>().ok();
            }
        }
        t.dirty = true;
        return;
    }

    let ts = Local::now().format("%H:%M:%S");
    let prefix = if is_err { "[ERR] " } else { "" };
    t.logs.push(format!("[{ts}] {prefix}{line}"));
    if t.logs.len() > 300 {
        let drain = t.logs.len() - 300;
        t.logs.drain(0..drain);
    }

    if line.contains("is Ready!") || line.contains("Break finished; resuming activity") {
        t.state = BotState::Online;
    } else if line.contains("break for") {
        t.state = BotState::Resting;
    } else if line.contains("Sleeping for") {
        t.state = BotState::Sleeping;
    } else if line.contains("Reconnecting in") {
        t.state = BotState::Reconnecting;
        t.reconnect_count += 1;
    } else if line.contains("Bot Disconnected!") {
        if t.state != BotState::Sleeping {
            t.state = BotState::Reconnecting;
        }
    } else if is_err || line.contains("Error:") {
        t.state = BotState::Error;
    }

    if let Some(idx) = line.find("Mineflayer ") {
        let rest = &line[idx + "Mineflayer ".len()..];
        let short = rest.split(',').next().unwrap_or(rest).trim();
        t.protocol_info = format!("MC {short}");
    }

    if let Some(idx) = line.find("server position #") {
        if let Some(brace) = line[idx..].find('{') {
            let json_part = line[idx + brace..].trim_end_matches('.');
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(json_part) {
                if let (Some(x), Some(y), Some(z)) = (
                    v.get("x").and_then(|n| n.as_f64()),
                    v.get("y").and_then(|n| n.as_f64()),
                    v.get("z").and_then(|n| n.as_f64()),
                ) {
                    t.position_info = format!("X:{:.0} Y:{:.0} Z:{:.0}", x, y, z);
                }
            }
        }
    }

    t.dirty = true;
}
