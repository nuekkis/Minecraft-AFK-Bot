use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use naui_winui3::Microsoft::UI::Dispatching::{DispatcherQueue, DispatcherQueueTimer};
use naui_winui3::Microsoft::UI::Xaml::Controls::Primitives::RangeBaseValueChangedEventHandler;
use naui_winui3::Microsoft::UI::Xaml::Controls::{
    Border, Button, Canvas, CheckBox, ComboBox, ContentControl, Control, Image, ScrollViewer,
    SelectionChangedEventHandler, Slider, TextBlock, TextBox,
};
use naui_winui3::Microsoft::UI::Xaml::Input::KeyEventHandler;
use naui_winui3::Microsoft::UI::Xaml::Markup::XamlReader;
use naui_winui3::Microsoft::UI::Xaml::Media::Imaging::BitmapImage;
use naui_winui3::Microsoft::UI::Xaml::Media::SolidColorBrush;
use naui_winui3::Microsoft::UI::Xaml::{FrameworkElement, RoutedEventHandler, UIElement};
use windows::Foundation::{PropertyValue, TimeSpan, TypedEventHandler, Uri};
use windows::System::VirtualKey;
use windows::UI::Color;
use windows_core::{IInspectable, Interface, Result, HSTRING};
use windows_numerics::Vector3;

use crate::bot_process::{BotManager, BotState};
use crate::config::{
    load_config, load_profiles, save_config, save_profiles, BotConfig, ServerProfile,
};

fn find_el<T: Interface>(root: &FrameworkElement, name: &str) -> Result<T> {
    root.FindName(&HSTRING::from(name))?.cast::<T>()
}

fn brush(a: u8, r: u8, g: u8, b: u8) -> Result<SolidColorBrush> {
    let b_obj = SolidColorBrush::new()?;
    b_obj.SetColor(Color {
        A: a,
        R: r,
        G: g,
        B: b,
    })?;
    Ok(b_obj)
}

fn set_checked(cb: &CheckBox, checked: bool) {
    if let Ok(pv) = PropertyValue::CreateBoolean(checked) {
        if let Ok(iref) = pv.cast::<windows::Foundation::IReference<bool>>() {
            let _ = cb.SetIsChecked(&iref);
        }
    }
}

fn is_checked(cb: &CheckBox) -> bool {
    cb.IsChecked()
        .ok()
        .and_then(|r| r.Value().ok())
        .unwrap_or(false)
}

fn path_to_file_uri(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    format!("file:///{s}")
}

fn make_font_family(font_spec: &str) -> Result<IInspectable> {
    let xaml = format!(
        r#"<TextBlock xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" FontFamily="{font_spec}"/>"#
    );
    let tb: TextBlock = XamlReader::Load(&HSTRING::from(xaml))?.cast()?;
    tb.GetValue(&TextBlock::FontFamilyProperty()?)
}

pub struct DashboardUi {
    root_font_host: ContentControl,
    use_minecraft_font: AtomicBool,
    font_toggle_button: Button,

    // Profiles
    profile_combo: ComboBox,
    save_profile_button: Button,
    delete_profile_button: Button,
    profiles: Mutex<Vec<ServerProfile>>,
    suppress_profile_event: AtomicBool,

    // Title bar & Hero HUD
    title_status_dot: Border,
    title_status_text: TextBlock,
    xp_accent_bar: Border,
    avatar_frame: Border,
    avatar_bg: Border,
    hero_bot_name: TextBlock,
    hero_server_addr: TextBlock,
    ping_status_text: TextBlock,
    hud_health_text: TextBlock,
    hud_food_text: TextBlock,
    hero_reconnect_text: TextBlock,

    // Config inputs
    server_host_box: TextBox,
    server_port_box: TextBox,
    bot_username_box: TextBox,
    chunk_slider: Slider,
    chunk_value_label: TextBlock,
    anti_afk_check: CheckBox,
    auto_reconnect_check: CheckBox,
    night_sleep_check: CheckBox,
    relog_check: CheckBox,
    relog_hours_box: TextBox,
    save_feedback_text: TextBlock,

    // Action buttons
    ping_button: Button,
    save_config_button: Button,
    toggle_bot_button: Button,
    restart_bot_button: Button,
    install_deps_button: Button,
    copy_log_button: Button,
    clear_log_button: Button,

    // Chat bar
    chat_input_box: TextBox,
    send_chat_button: Button,

    // Telemetry & Console
    stat_status_text: TextBlock,
    stat_uptime_text: TextBlock,
    stat_coords_text: TextBlock,
    console_text_block: TextBlock,
    console_scroll_viewer: ScrollViewer,

    _timer: DispatcherQueueTimer,
    _anim_timer: DispatcherQueueTimer,
}

impl DashboardUi {
    pub fn bind(root: &FrameworkElement, manager: Arc<BotManager>) -> Result<Arc<Self>> {
        let root_font_host: ContentControl = root.cast()?;

        // Load atmospheric Minecraft background image
        let bg_img_opt = find_el::<Image>(root, "BackgroundImage").ok();
        if let Some(bg_img) = &bg_img_opt {
            let bg_path = manager.bot_root.join("ui").join("assets").join("bg.jpg");
            if bg_path.is_file() {
                if let Ok(uri) = Uri::CreateUri(&HSTRING::from(path_to_file_uri(&bg_path))) {
                    if let Ok(bmp) = BitmapImage::CreateInstanceWithUriSource(&uri) {
                        let _ = bg_img.SetSource(&bmp);
                    }
                }
            }
        }

        // Collect floating pixel spore/firefly particles
        let mut particles: Vec<UIElement> = Vec::with_capacity(12);
        for i in 0..12 {
            if let Ok(p) = find_el::<UIElement>(root, &format!("P{i}")) {
                particles.push(p);
            }
        }

        let font_toggle_button: Button = find_el(root, "FontToggleButton")?;
        let profile_combo: ComboBox = find_el(root, "ProfileComboBox")?;
        let save_profile_button: Button = find_el(root, "SaveProfileButton")?;
        let delete_profile_button: Button = find_el(root, "DeleteProfileButton")?;

        let title_status_dot: Border = find_el(root, "TitleStatusDot")?;
        let title_status_text: TextBlock = find_el(root, "TitleStatusText")?;
        let xp_accent_bar: Border = find_el(root, "XpAccentBar")?;
        let avatar_frame: Border = find_el(root, "AvatarFrame")?;
        let avatar_bg: Border = find_el(root, "AvatarBg")?;
        let hero_bot_name: TextBlock = find_el(root, "HeroBotName")?;
        let hero_server_addr: TextBlock = find_el(root, "HeroServerAddr")?;
        let ping_status_text: TextBlock = find_el(root, "PingStatusText")?;
        let hud_health_text: TextBlock = find_el(root, "HudHealthText")?;
        let hud_food_text: TextBlock = find_el(root, "HudFoodText")?;
        let hero_reconnect_text: TextBlock = find_el(root, "HeroReconnectText")?;

        let server_host_box: TextBox = find_el(root, "ServerHostBox")?;
        let server_port_box: TextBox = find_el(root, "ServerPortBox")?;
        let bot_username_box: TextBox = find_el(root, "BotUsernameBox")?;
        let chunk_slider: Slider = find_el(root, "ChunkSlider")?;
        let chunk_value_label: TextBlock = find_el(root, "ChunkValueLabel")?;
        let anti_afk_check: CheckBox = find_el(root, "AntiAfkCheck")?;
        let auto_reconnect_check: CheckBox = find_el(root, "AutoReconnectCheck")?;
        let night_sleep_check: CheckBox = find_el(root, "NightSleepCheck")?;
        let relog_check: CheckBox = find_el(root, "RelogCheck")?;
        let relog_hours_box: TextBox = find_el(root, "RelogHoursBox")?;
        let save_feedback_text: TextBlock = find_el(root, "SaveFeedbackText")?;

        let ping_button: Button = find_el(root, "PingButton")?;
        let save_config_button: Button = find_el(root, "SaveConfigButton")?;
        let toggle_bot_button: Button = find_el(root, "ToggleBotButton")?;
        let restart_bot_button: Button = find_el(root, "RestartBotButton")?;
        let install_deps_button: Button = find_el(root, "InstallDepsButton")?;
        let copy_log_button: Button = find_el(root, "CopyLogButton")?;
        let clear_log_button: Button = find_el(root, "ClearLogButton")?;

        let chat_input_box: TextBox = find_el(root, "ChatInputBox")?;
        let send_chat_button: Button = find_el(root, "SendChatButton")?;

        let stat_status_text: TextBlock = find_el(root, "StatStatusText")?;
        let stat_uptime_text: TextBlock = find_el(root, "StatUptimeText")?;
        let stat_coords_text: TextBlock = find_el(root, "StatCoordsText")?;
        let console_text_block: TextBlock = find_el(root, "ConsoleTextBlock")?;
        let console_scroll_viewer: ScrollViewer = find_el(root, "ConsoleScrollViewer")?;

        let queue = DispatcherQueue::GetForCurrentThread()?;
        let timer = queue.CreateTimer()?;
        timer.SetInterval(TimeSpan { Duration: 5_000_000 })?;

        let anim_timer = queue.CreateTimer()?;
        anim_timer.SetInterval(TimeSpan { Duration: 330_000 })?; // ~30 FPS smooth background + fireflies

        let initial_cfg = load_config(&manager.bot_root).unwrap_or_else(|err| {
            manager.push_log(&format!("⚠️ {err}"));
            BotConfig::default()
        });
        let initial_profiles = load_profiles(&manager.bot_root, &initial_cfg);
        let initial_mc_font = initial_cfg.use_minecraft_font;

        let ui = Arc::new(Self {
            root_font_host,
            use_minecraft_font: AtomicBool::new(initial_mc_font),
            font_toggle_button,
            profile_combo,
            save_profile_button,
            delete_profile_button,
            profiles: Mutex::new(initial_profiles),
            suppress_profile_event: AtomicBool::new(false),
            title_status_dot,
            title_status_text,
            xp_accent_bar,
            avatar_frame,
            avatar_bg,
            hero_bot_name,
            hero_server_addr,
            ping_status_text,
            hud_health_text,
            hud_food_text,
            hero_reconnect_text,
            server_host_box,
            server_port_box,
            bot_username_box,
            chunk_slider,
            chunk_value_label,
            anti_afk_check,
            auto_reconnect_check,
            night_sleep_check,
            relog_check,
            relog_hours_box,
            save_feedback_text,
            ping_button,
            save_config_button,
            toggle_bot_button,
            restart_bot_button,
            install_deps_button,
            copy_log_button,
            clear_log_button,
            chat_input_box,
            send_chat_button,
            stat_status_text,
            stat_uptime_text,
            stat_coords_text,
            console_text_block,
            console_scroll_viewer,
            _timer: timer.clone(),
            _anim_timer: anim_timer.clone(),
        });

        // Smooth GPU Ken Burns background drift + floating Minecraft firefly/spore particles
        {
            let anim_start = Instant::now();
            let bg_ui = bg_img_opt.and_then(|img| img.cast::<UIElement>().ok());
            anim_timer.Tick(&TypedEventHandler::<DispatcherQueueTimer, IInspectable>::new(
                move |_, _| {
                    let t = anim_start.elapsed().as_secs_f32();
                    if let Some(bg) = &bg_ui {
                        let tx = (t * 0.22).sin() * 26.0;
                        let ty = (t * 0.16).cos() * 16.0;
                        let sc = 1.035 + (t * 0.14).sin() * 0.025;
                        let _ = bg.SetTranslation(Vector3 { X: tx, Y: ty, Z: 0.0 });
                        let _ = bg.SetScale(Vector3 { X: sc, Y: sc, Z: 1.0 });
                    }
                    for (idx, p) in particles.iter().enumerate() {
                        let f = idx as f64;
                        let speed = 14.0 + (idx % 4) as f64 * 7.0;
                        let base_x = 90.0 + (f * 137.5) % 1450.0;
                        let sway = ((t as f64) * (0.6 + (idx % 3) as f64 * 0.25) + f).sin() * 28.0;
                        let y = 920.0 - (((t as f64) * speed + f * 83.0) % 980.0);
                        let alpha = 0.22 + 0.55 * (((t as f64) * 1.4 + f * 1.1).sin() * 0.5 + 0.5);
                        let _ = Canvas::SetLeft(p, base_x + sway);
                        let _ = Canvas::SetTop(p, y);
                        let _ = p.SetOpacity(alpha);
                    }
                    Ok(())
                },
            ))?;
            anim_timer.Start()?;
        }

        ui.apply_config_to_form(&initial_cfg);
        ui.apply_font(&manager.bot_root, initial_mc_font);
        ui.populate_profile_combo(0);

        if !manager.has_node_modules() {
            manager.push_log(
                "ℹ️ 'mineflayer' kurulu değil. '📦 Kur' butonuna basarak kurabilirsiniz.",
            );
        }

        // Font toggle button (Modern <-> Minecraft pixel font)
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.font_toggle_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    let next = !ui_ref.use_minecraft_font.load(Ordering::Relaxed);
                    ui_ref.use_minecraft_font.store(next, Ordering::Relaxed);
                    ui_ref.apply_font(&mgr.bot_root, next);
                    if let Ok(cfg) = ui_ref.read_form_config() {
                        let _ = save_config(&mgr.bot_root, &cfg);
                    }
                    Ok(())
                }))?;
        }

        // Profile selection changed
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.profile_combo
                .SelectionChanged(&SelectionChangedEventHandler::new(move |_, _| {
                    if ui_ref.suppress_profile_event.load(Ordering::Relaxed) {
                        return Ok(());
                    }
                    if let Ok(idx) = ui_ref.profile_combo.SelectedIndex() {
                        if idx >= 0 {
                            let chosen = {
                                let list = ui_ref.profiles.lock().unwrap();
                                list.get(idx as usize).cloned()
                            };
                            if let Some(p) = chosen {
                                ui_ref.apply_config_to_form(&p.config);
                                let _ = save_config(&mgr.bot_root, &p.config);
                                mgr.push_log(&format!("📂 Profil yüklendi: {}", p.name));
                            }
                        }
                    }
                    Ok(())
                }))?;
        }

        // Save/Add Profile
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.save_profile_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    if let Ok(cfg) = ui_ref.read_form_config() {
                        let name = format!("{} ({})", cfg.bot_username, cfg.server_host);
                        let new_idx = {
                            let mut list = ui_ref.profiles.lock().unwrap();
                            if let Some(pos) = list.iter().position(|p| p.name == name) {
                                list[pos].config = cfg.clone();
                                pos
                            } else {
                                list.push(ServerProfile {
                                    name: name.clone(),
                                    config: cfg.clone(),
                                });
                                list.len() - 1
                            }
                        };
                        let snapshot = ui_ref.profiles.lock().unwrap().clone();
                        let _ = save_profiles(&mgr.bot_root, &snapshot);
                        let _ = save_config(&mgr.bot_root, &cfg);
                        ui_ref.populate_profile_combo(new_idx);
                        mgr.push_log(&format!("⭐ Profil kaydedildi: {name}"));
                    }
                    Ok(())
                }))?;
        }

        // Delete Profile
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.delete_profile_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    let idx = ui_ref.profile_combo.SelectedIndex().unwrap_or(-1);
                    if idx >= 0 {
                        let removed = {
                            let mut list = ui_ref.profiles.lock().unwrap();
                            if list.len() > 1 && (idx as usize) < list.len() {
                                Some(list.remove(idx as usize))
                            } else {
                                None
                            }
                        };
                        if let Some(r) = removed {
                            let snapshot = ui_ref.profiles.lock().unwrap().clone();
                            let _ = save_profiles(&mgr.bot_root, &snapshot);
                            ui_ref.populate_profile_combo(0);
                            mgr.push_log(&format!("🗑️ Profil silindi: {}", r.name));
                        } else {
                            mgr.push_log("ℹ️ En az 1 profil kalmalıdır.");
                        }
                    }
                    Ok(())
                }))?;
        }

        // Ping Server button
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.ping_button.Click(&RoutedEventHandler::new(move |_, _| {
                if let Ok(cfg) = ui_ref.read_form_config() {
                    mgr.ping_server(cfg.server_host, cfg.server_port);
                }
                Ok(())
            }))?;
        }

        // Chunk Slider live label update
        {
            let ui_ref = Arc::clone(&ui);
            ui.chunk_slider
                .ValueChanged(&RangeBaseValueChangedEventHandler::new(move |_, args| {
                    if let Some(a) = args.as_ref() {
                        if let Ok(val) = a.NewValue() {
                            let chunks = val.round() as u8;
                            let _ = ui_ref
                                .chunk_value_label
                                .SetText(&HSTRING::from(format!("{chunks} chunk")));
                        }
                    }
                    Ok(())
                }))?;
        }

        // Save Config button
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.save_config_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    ui_ref.handle_save_config(&mgr);
                    Ok(())
                }))?;
        }

        // Start / Stop Bot button
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.toggle_bot_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    if mgr.is_running() {
                        mgr.stop();
                    } else {
                        ui_ref.handle_save_config(&mgr);
                        if let Err(e) = mgr.start() {
                            mgr.push_log(&format!("❌ {e}"));
                        }
                    }
                    ui_ref.refresh_from_telemetry(&mgr);
                    Ok(())
                }))?;
        }

        // Restart Bot button
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.restart_bot_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    ui_ref.handle_save_config(&mgr);
                    if let Err(e) = mgr.restart() {
                        mgr.push_log(&format!("❌ {e}"));
                    }
                    ui_ref.refresh_from_telemetry(&mgr);
                    Ok(())
                }))?;
        }

        // Install Dependencies button
        {
            let mgr = Arc::clone(&manager);
            ui.install_deps_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    mgr.install_dependencies();
                    Ok(())
                }))?;
        }

        // Copy Log button
        {
            let mgr = Arc::clone(&manager);
            ui.copy_log_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    mgr.copy_logs_to_clipboard();
                    Ok(())
                }))?;
        }

        // Clear Log button
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.clear_log_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    mgr.clear_logs();
                    ui_ref.refresh_from_telemetry(&mgr);
                    Ok(())
                }))?;
        }

        // Send Chat / Command button
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.send_chat_button
                .Click(&RoutedEventHandler::new(move |_, _| {
                    ui_ref.handle_send_chat(&mgr);
                    Ok(())
                }))?;
        }

        // Enter key in Chat Input
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            ui.chat_input_box
                .KeyDown(&KeyEventHandler::new(move |_, args| {
                    if let Some(a) = args.as_ref() {
                        if a.Key().ok() == Some(VirtualKey::Enter) {
                            ui_ref.handle_send_chat(&mgr);
                        }
                    }
                    Ok(())
                }))?;
        }

        // Live 500ms telemetry timer
        {
            let ui_ref = Arc::clone(&ui);
            let mgr = Arc::clone(&manager);
            timer.Tick(&TypedEventHandler::<DispatcherQueueTimer, IInspectable>::new(
                move |_, _| {
                    ui_ref.refresh_from_telemetry(&mgr);
                    Ok(())
                },
            ))?;
            timer.Start()?;
        }

        ui.refresh_from_telemetry(&manager);
        Ok(ui)
    }

    fn apply_font(&self, _bot_root: &Path, minecraft_mode: bool) {
        let (ui_font, mono_font, btn_label) = if minecraft_mode {
            ("Monocraft", "Monocraft", "Font: Minecraft")
        } else {
            ("Segoe UI", "Consolas", "Font: Modern")
        };

        if let Ok(lbl) = PropertyValue::CreateString(&HSTRING::from(btn_label)) {
            let _ = self.font_toggle_button.SetContent(&lbl);
        }

        if let (Ok(dp_ctrl), Ok(ff_ui)) = (Control::FontFamilyProperty(), make_font_family(&ui_font))
        {
            let _ = self.root_font_host.SetValue(&dp_ctrl, &ff_ui);
            let _ = self.toggle_bot_button.SetValue(&dp_ctrl, &ff_ui);
            let _ = self.save_config_button.SetValue(&dp_ctrl, &ff_ui);
            let _ = self.server_host_box.SetValue(&dp_ctrl, &ff_ui);
            let _ = self.server_port_box.SetValue(&dp_ctrl, &ff_ui);
            let _ = self.bot_username_box.SetValue(&dp_ctrl, &ff_ui);
            let _ = self.chat_input_box.SetValue(&dp_ctrl, &ff_ui);
            let _ = self.profile_combo.SetValue(&dp_ctrl, &ff_ui);
        }

        if let (Ok(dp_tb), Ok(ff_mono)) = (
            TextBlock::FontFamilyProperty(),
            make_font_family(&mono_font),
        ) {
            let _ = self.console_text_block.SetValue(&dp_tb, &ff_mono);
            let _ = self.stat_uptime_text.SetValue(&dp_tb, &ff_mono);
            let _ = self.stat_coords_text.SetValue(&dp_tb, &ff_mono);
            let _ = self.stat_status_text.SetValue(&dp_tb, &ff_mono);
            let _ = self.hero_bot_name.SetValue(&dp_tb, &ff_mono);
            let _ = self.hero_server_addr.SetValue(&dp_tb, &ff_mono);
            let _ = self.title_status_text.SetValue(&dp_tb, &ff_mono);
        }
    }

    fn populate_profile_combo(&self, select_idx: usize) {
        let names: Vec<String> = {
            let list = self.profiles.lock().unwrap();
            list.iter().map(|p| p.name.clone()).collect()
        };
        self.suppress_profile_event.store(true, Ordering::Relaxed);
        if let Ok(items) = self.profile_combo.Items() {
            let _ = items.Clear();
            for name in &names {
                if let Ok(val) = PropertyValue::CreateString(&HSTRING::from(name)) {
                    let _ = items.Append(&val);
                }
            }
            if !names.is_empty() {
                let idx = select_idx.min(names.len() - 1) as i32;
                let _ = self.profile_combo.SetSelectedIndex(idx);
            }
        }
        self.suppress_profile_event.store(false, Ordering::Relaxed);
    }

    fn handle_send_chat(&self, manager: &BotManager) {
        if let Ok(raw) = self.chat_input_box.Text() {
            let msg = raw.to_string();
            if msg.trim().is_empty() {
                return;
            }
            match manager.send_chat(&msg) {
                Ok(()) => {
                    let _ = self.chat_input_box.SetText(&HSTRING::new());
                }
                Err(e) => manager.push_log(&format!("⚠️ {e}")),
            }
        }
    }

    fn apply_config_to_form(&self, cfg: &BotConfig) {
        let _ = self.server_host_box.SetText(&HSTRING::from(&cfg.server_host));
        let _ = self
            .server_port_box
            .SetText(&HSTRING::from(cfg.server_port.to_string()));
        let _ = self
            .bot_username_box
            .SetText(&HSTRING::from(&cfg.bot_username));
        let chunks = cfg.bot_chunk.clamp(1, 6);
        let _ = self.chunk_slider.SetValue2(chunks as f64);
        let _ = self
            .chunk_value_label
            .SetText(&HSTRING::from(format!("{chunks} chunk")));
        set_checked(&self.anti_afk_check, cfg.anti_afk_enabled);
        set_checked(&self.auto_reconnect_check, cfg.auto_reconnect);
        set_checked(&self.night_sleep_check, cfg.night_sleep_enabled);
        set_checked(&self.relog_check, cfg.relog_enabled);
        let hours_fmt = if (cfg.relog_interval_hours.fract()).abs() < 0.001 {
            format!("{:.0}", cfg.relog_interval_hours)
        } else {
            format!("{:.1}", cfg.relog_interval_hours)
        };
        let _ = self.relog_hours_box.SetText(&HSTRING::from(hours_fmt));

        self.update_hero_identity(cfg);
    }

    fn update_hero_identity(&self, cfg: &BotConfig) {
        let _ = self
            .hero_bot_name
            .SetText(&HSTRING::from(&cfg.bot_username));
        let _ = self.hero_server_addr.SetText(&HSTRING::from(format!(
            "{}:{}",
            cfg.server_host, cfg.server_port
        )));
    }

    fn read_form_config(&self) -> Result<BotConfig> {
        let host = self.server_host_box.Text()?.to_string().trim().to_string();
        let port = self
            .server_port_box
            .Text()?
            .to_string()
            .trim()
            .parse::<u16>()
            .unwrap_or(25565);
        let username = self.bot_username_box.Text()?.to_string().trim().to_string();
        let chunk = self.chunk_slider.Value()?.round().clamp(1.0, 6.0) as u8;

        let relog_hours = self
            .relog_hours_box
            .Text()?
            .to_string()
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .unwrap_or(1.0)
            .clamp(0.05, 24.0);

        Ok(BotConfig {
            server_host: if host.is_empty() {
                "example.aternos.me".to_string()
            } else {
                host
            },
            server_port: port,
            bot_username: if username.is_empty() {
                "MyBot".to_string()
            } else {
                username
            },
            bot_chunk: chunk,
            night_sleep_enabled: is_checked(&self.night_sleep_check),
            anti_afk_enabled: is_checked(&self.anti_afk_check),
            auto_reconnect: is_checked(&self.auto_reconnect_check),
            time_zone: "Europe/Istanbul".to_string(),
            use_minecraft_font: self.use_minecraft_font.load(Ordering::Relaxed),
            relog_enabled: is_checked(&self.relog_check),
            relog_interval_hours: relog_hours,
        })
    }

    fn handle_save_config(&self, manager: &BotManager) {
        if let Ok(cfg) = self.read_form_config() {
            match save_config(&manager.bot_root, &cfg) {
                Ok(()) => {
                    self.update_hero_identity(&cfg);
                    let _ = self.save_feedback_text.SetText(&HSTRING::from("✓ Kaydedildi"));
                    manager.push_log(&format!(
                        "💾 config.json kaydedildi ({}:{}, Bot: {}).",
                        cfg.server_host, cfg.server_port, cfg.bot_username
                    ));
                }
                Err(e) => {
                    let _ = self.save_feedback_text.SetText(&HSTRING::from("Hata!"));
                    manager.push_log(&format!("❌ {e}"));
                }
            }
        }
    }

    fn refresh_from_telemetry(&self, manager: &BotManager) {
        let running = manager.is_running();

        let (state, elapsed_secs, protocol, pos, health, food, ping_txt, ping_ok, reconnects, logs_opt) = {
            let mut t = manager.telemetry.lock().unwrap();
            let elapsed = t.started_at.map(|s| s.elapsed().as_secs()).unwrap_or(0);
            let logs = if t.dirty {
                t.dirty = false;
                Some(t.logs.join("\r\n"))
            } else {
                None
            };
            (
                t.state,
                elapsed,
                t.protocol_info.clone(),
                t.position_info.clone(),
                t.health,
                t.food,
                t.ping_status.clone(),
                t.ping_ok,
                t.reconnect_count,
                logs,
            )
        };

        let h = elapsed_secs / 3600;
        let m = (elapsed_secs % 3600) / 60;
        let s = elapsed_secs % 60;
        let _ = self
            .stat_uptime_text
            .SetText(&HSTRING::from(format!("{h:02}:{m:02}:{s:02}")));

        let label = state.label();
        let _ = self.title_status_text.SetText(&HSTRING::from(label));
        let _ = self.stat_status_text.SetText(&HSTRING::from(label));

        let hp_str = match health {
            Some(v) => format!("❤ {v}/20"),
            None => "❤ --/20".to_string(),
        };
        let food_str = match food {
            Some(v) => format!("🍖 {v}/20"),
            None => "🍖 --/20".to_string(),
        };
        let chunk_val = self.chunk_slider.Value().unwrap_or(2.0).round() as u8;
        let _ = self.hud_health_text.SetText(&HSTRING::from(hp_str));
        let _ = self.hud_food_text.SetText(&HSTRING::from(food_str));
        let _ = self
            .hero_reconnect_text
            .SetText(&HSTRING::from(format!("↻ {reconnects} • C:{chunk_val}")));

        let _ = self
            .ping_status_text
            .SetText(&HSTRING::from(format!("Ping: {ping_txt}")));
        let ping_col = match ping_ok {
            Some(true) => (255, 92, 230, 122),
            Some(false) => (255, 240, 107, 107),
            None => (255, 126, 150, 134),
        };
        if let Ok(b) = brush(ping_col.0, ping_col.1, ping_col.2, ping_col.3) {
            let _ = self.ping_status_text.SetForeground(&b);
        }

        let coord_summary = if pos != "—" {
            format!("{protocol} • {pos}")
        } else {
            protocol
        };
        let _ = self
            .stat_coords_text
            .SetText(&HSTRING::from(coord_summary));

        let (dot_color, avatar_bg_col, avatar_border_col, xp_col) = match state {
            BotState::Online => (
                (255, 76, 224, 111),
                (255, 58, 179, 82),
                (255, 87, 227, 122),
                (255, 62, 196, 93),
            ),
            BotState::Starting | BotState::Reconnecting | BotState::Resting => (
                (255, 242, 184, 75),
                (255, 138, 108, 42),
                (255, 242, 184, 75),
                (255, 242, 184, 75),
            ),
            BotState::Sleeping => (
                (255, 105, 210, 231),
                (255, 45, 92, 117),
                (255, 105, 210, 231),
                (255, 76, 201, 240),
            ),
            BotState::Error => (
                (255, 224, 72, 72),
                (255, 128, 36, 36),
                (255, 240, 91, 91),
                (255, 224, 72, 72),
            ),
            BotState::Offline => (
                (255, 125, 140, 130),
                (255, 46, 66, 53),
                (255, 61, 84, 70),
                (255, 45, 158, 71),
            ),
        };

        if let Ok(b) = brush(dot_color.0, dot_color.1, dot_color.2, dot_color.3) {
            let _ = self.title_status_dot.SetBackground(&b);
            let _ = self.stat_status_text.SetForeground(&b);
        }
        if let Ok(b) = brush(
            avatar_bg_col.0,
            avatar_bg_col.1,
            avatar_bg_col.2,
            avatar_bg_col.3,
        ) {
            let _ = self.avatar_bg.SetBackground(&b);
        }
        if let Ok(b) = brush(
            avatar_border_col.0,
            avatar_border_col.1,
            avatar_border_col.2,
            avatar_border_col.3,
        ) {
            let _ = self.avatar_frame.SetBorderBrush(&b);
        }
        if let Ok(b) = brush(xp_col.0, xp_col.1, xp_col.2, xp_col.3) {
            let _ = self.xp_accent_bar.SetBackground(&b);
        }

        if running {
            if let Ok(lbl) = PropertyValue::CreateString(&HSTRING::from("■  BOTU DURDUR")) {
                let _ = self.toggle_bot_button.SetContent(&lbl);
            }
            if let Ok(b) = brush(255, 201, 54, 54) {
                let _ = self.toggle_bot_button.SetBackground(&b);
            }
            if let Ok(b) = brush(255, 240, 91, 91) {
                let _ = self.toggle_bot_button.SetBorderBrush(&b);
            }
        } else {
            if let Ok(lbl) = PropertyValue::CreateString(&HSTRING::from("▶  BOTU BAŞLAT")) {
                let _ = self.toggle_bot_button.SetContent(&lbl);
            }
            if let Ok(b) = brush(255, 47, 168, 79) {
                let _ = self.toggle_bot_button.SetBackground(&b);
            }
            if let Ok(b) = brush(255, 87, 227, 122) {
                let _ = self.toggle_bot_button.SetBorderBrush(&b);
            }
        }

        if let Some(log_text) = logs_opt {
            let _ = self.console_text_block.SetText(&HSTRING::from(log_text));
            let _ = self.console_scroll_viewer.UpdateLayout();
            if let Ok(max_h) = self.console_scroll_viewer.ScrollableHeight() {
                if let Ok(pv) = PropertyValue::CreateDouble(max_h) {
                    if let Ok(iref) = pv.cast::<windows::Foundation::IReference<f64>>() {
                        let _ = self.console_scroll_viewer.ChangeView(None, Some(&iref), None);
                    }
                }
            }
        }
    }
}
