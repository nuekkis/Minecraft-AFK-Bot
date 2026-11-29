<!-- Last updated: 2026-11-29 -->
# 🤖 Nue McBot — Minecraft AFK Bot (Mineflayer + WinUI 3 / Rust GUI)

A native **Windows 11 WinUI 3 + Rust** desktop interface and patch for [nuekkis/Minecraft-AFK-Bot](https://github.com/nuekkis/Minecraft-AFK-Bot), featuring a Minecraft Deepslate & Emerald aesthetic.

## 🖥️ Nue McBot Desktop GUI (`ui/`)

* **Native WinUI 3 + Rust** (`naui-winui3` + `windows-rs`, zero Electron/WebView overhead)
* **Animated Minecraft Aesthetic**: Animated twilight spruce & deepslate background with floating pixel firefly particles, reactive pixel-art bot avatar, custom app icon, and a switchable **Modern / Minecraft (`Monocraft`)** font toggle
* **Server Profiles & Visual `config.json` Editor**: Manage multiple servers (`profiles.json`), edit host/port/username/chunk radius (`1–6`), and toggle Anti-AFK movement, Auto-Reconnect, Night Sleep, and **Periodic Relog** (custom interval in hours, e.g. `1`, `2.5`)
* **Live Telemetry, Ping & In-Game Chat**: Built-in TCP server ping check, real-time uptime, live `❤` Health / `🍖` Food HUD, protocol & spawn coordinates, auto-scrolling console, and a chat/command input bar (`/login`, `/register`, chat)
* **Backwards Compatible `bot.js`**: All new `config.json` fields are optional; running `node bot.js` directly continues to work with existing configs

### Running or Building the GUI

```powershell
# 1. Install Node.js bot dependencies
npm install

# 2. Build the native Rust + WinUI 3 desktop app
cd ui
cargo build --release
```

Then run `start-ui.bat` or `ui\target\release\minecraft-afk-bot-ui.exe`.

---

This is a lightweight Minecraft Java AFK Bot powered by [Mineflayer](https://github.com/PrismarineJS/mineflayer). It connects to a Java server, performs basic movements to avoid AFK detection, and can be customized via a simple configuration file.

<p>
  <a href="https://discord.gg/SjQydGvs5p" target="_blank">
    <img src="https://img.shields.io/badge/Discord-Join-7289DA?logo=discord&logoColor=white" alt="Discord" width="300" />
  </a>
</p>
<p>

# ⭐ Star this project, fork and use!

## ⚠️ Warning Before You Begin

- Before starting the bot, please make sure that the Offline Mode (Pirated/Not Original) option in the settings section of your Aternos server is active.

- Secure the bot to protect it from monsters in the game.

---

## ✨ Features

* Connect to Minecraft Java servers (IP + port)
* Customize bot username
* Control chunk loading and memory usage
* Periodic chunk pruning to reduce resource usage
* Auto-movement behavior: step forward/backward, jump, sneak, loop
* Easy configuration via `config.json`

---

## ⚡ Installation

### 1. Clone the repository

```bash
git clone https://github.com/nuekkis/Minecraft-AFK-Bot.git
cd Minecraft-AFK-Bot
```

### 2. Install dependencies

```bash
npm install
```

### 3. Configure `config.json`

```json
{
  "serverHost": "yourserver.aternos.me",
  "serverPort": 25565,
  "botUsername": "MyBotName",
  "botChunk": 4
}
```

> ⚠️ Make sure the server is in offline mode if you're not using premium accounts.

---

## 🤖 Starting the Bot

```bash
node bot.js
```

On successful connection:

* You'll see `✅ BotName is Ready!` in the console
* After 5 seconds, all loaded chunks are cleared
* Every 20 seconds, any chunks beyond a 6-chunk radius will be removed

---

## ⚙️ Configuration Options (`config.json`)

| Key            | Description                                |
| -------------- | ------------------------------------------ |
| `serverHost`         | IP or domain of your Minecraft server      |
| `serverPort`         | Server port (default is 25565)             |
| `botUsername`     | The bot's visible name in-game             |
| `botChunk` | Radius of loaded chunks (recommended: 1–6) |

---

## ⚠️ Notes

* **Skins**: Skins might not appear properly if the server is in offline mode.
* **Sneak Movement**: The bot uses `setControlState('sneak', true)`, but some servers may block or ignore this action.
* **AFK Prevention**: The bot periodically moves, sneaks, and jumps to prevent disconnection due to inactivity.

---

## 📚 Resources & Contributions

* [Mineflayer Docs](https://mineflayer.prismarine.js.org/)
* [PrismarineJS GitHub](https://github.com/PrismarineJS/)

Feel free to contribute by opening a pull request or submitting an issue.

---

## 📄 License

This project is licensed under the MIT License.

---

Get started now and keep your server active with a smart, customizable bot! ⛏️
