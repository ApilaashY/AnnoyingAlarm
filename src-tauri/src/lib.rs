use chrono::{DateTime, Local, NaiveDate, Timelike};
use rand::Rng;
use serde::Serialize;
use serde_json::json;
use std::{sync::Mutex, thread, time::Duration};
use tauri::{
    AppHandle, PhysicalPosition, PhysicalSize, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri::{
    Manager, WindowEvent,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_store::StoreExt;

#[derive(Clone, Copy, Serialize)]
struct MathProblem {
    left: u32,
    right: u32,
}

impl MathProblem {
    fn is_correct(self, answer: u32) -> bool {
        answer == self.left + self.right
    }
}

type AlarmChallenge = Mutex<Option<MathProblem>>;

#[tauri::command]
fn get_challenge(
    window: WebviewWindow,
    challenge: State<'_, AlarmChallenge>,
) -> Result<MathProblem, String> {
    if !window.label().starts_with("overlay-") {
        return Err("The challenge is only available in an alarm overlay".into());
    }
    challenge
        .lock()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "No alarm challenge is active".into())
}

#[tauri::command]
fn answer_challenge(
    app: AppHandle,
    window: WebviewWindow,
    challenge: State<'_, AlarmChallenge>,
    answer: u32,
) -> Result<bool, String> {
    if !window.label().starts_with("overlay-") {
        return Err("The challenge can only be answered in an alarm overlay".into());
    }
    let mut active = challenge.lock().map_err(|e| e.to_string())?;
    let problem = active.ok_or("No alarm challenge is active")?;
    if !problem.is_correct(answer) {
        return Ok(false);
    }
    for window in app
        .webview_windows()
        .into_values()
        .filter(|window| window.label().starts_with("overlay-"))
    {
        window
            .destroy()
            .map_err(|e| format!("Failed to close alarm overlay: {e}"))?;
    }
    *active = None;
    Ok(true)
}

#[tauri::command]
fn save_url(app: tauri::AppHandle, url: &str) -> Result<bool, String> {
    let store = app.store("store.json").map_err(|e| e.to_string())?;
    store.set("youtube-url", json!({ "value": url }));
    store.save().map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
fn get_url(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let store = app.store("store.json").map_err(|e| e.to_string())?;
    let value = store.get("youtube-url");
    if let Some(value) = value {
        value["value"]
            .as_str()
            .map(|url| Some(url.to_string()))
            .ok_or_else(|| "Saved URL is invalid".to_string())
    } else {
        Ok(None)
    }
}

fn maximize_system_volume() {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("osascript")
            .arg("-e")
            .arg("set volume output volume 100")
            .output();
    }

    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("powershell")
            .arg("-Command")
            .arg("(New-Object -ComObject WScript.Shell).SendKeys([char]0xAE * 50)")
            .output();
    }
}

fn open_screen_overlays(app: tauri::AppHandle) -> Result<(), String> {
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    if monitors.is_empty() {
        return Err("No displays are available for the alarm overlay".into());
    }

    let challenge = app.state::<AlarmChallenge>();
    let mut active = challenge.lock().map_err(|e| e.to_string())?;
    if active.is_some() {
        return Err("An alarm challenge is already active".into());
    }
    let mut rng = rand::rng();
    *active = Some(MathProblem {
        left: rng.random_range(10..100),
        right: rng.random_range(10..100),
    });

    maximize_system_volume();

    let mut windows = Vec::new();
    let result = (|| {
        for (idx, monitor) in monitors.into_iter().enumerate() {
            let label = format!("overlay-{idx}");
            let pos: PhysicalPosition<i32> = *monitor.position();
            let size: PhysicalSize<u32> = *monitor.size();
            let window = WebviewWindowBuilder::new(
                &app,
                &label,
                WebviewUrl::App("index.html?overlay=1".into()),
            )
            .title("Alarm")
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .shadow(false)
            .visible(false)
            .build()
            .map_err(|e| e.to_string())?;
            windows.push(window);
            let window = windows.last().expect("window was just added");
            window.set_position(pos).map_err(|e| e.to_string())?;
            window.set_size(size).map_err(|e| e.to_string())?;
        }
        for window in &windows {
            window.show().map_err(|e| e.to_string())?;
        }
        if let Some(window) = windows.first() {
            window.set_focus().map_err(|e| e.to_string())?;
        }
        Ok(())
    })();

    if result.is_err() {
        for window in windows {
            if let Err(error) = window.destroy() {
                eprintln!("Failed to clean up alarm overlay: {error}");
            }
        }
        *active = None;
    }
    result
}

#[tauri::command]
fn save_alarm_time(app: tauri::AppHandle, hours: u32, minutes: u32) -> Result<bool, String> {
    if hours > 23 || minutes > 59 {
        return Err("Invalid time: hours must be 0-23, minutes must be 0-59".into());
    }
    let store = app.store("store.json").map_err(|e| e.to_string())?;
    store.set("alarm-time", json!({ "hours": hours, "minutes": minutes }));
    store.save().map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
fn get_alarm_time(app: tauri::AppHandle) -> Result<String, String> {
    let store = app.store("store.json").map_err(|e| e.to_string())?;
    let value = store.get("alarm-time");
    if let Some(value) = value {
        let hours = value["hours"].as_u64().ok_or("Invalid alarm time hours")?;
        let minutes = value["minutes"]
            .as_u64()
            .ok_or("Invalid alarm time minutes")?;
        Ok(format!("{:02}:{:02}", hours, minutes))
    } else {
        Ok("08:00".to_string())
    }
}

fn show_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Err(error) = window.show().and_then(|_| window.set_focus()) {
            eprintln!("Failed to show the alarm window: {error}");
        }
    } else {
        eprintln!("Failed to show the alarm window: main window not found");
    }
}

fn alarm_due(
    now: DateTime<Local>,
    alarm_hours: u32,
    alarm_minutes: u32,
    last_fired: Option<NaiveDate>,
) -> bool {
    now.hour() == alarm_hours
        && now.minute() == alarm_minutes
        && now.second() == 0
        && last_fired != Some(now.date_naive())
}

fn start_scheduler(app: tauri::AppHandle) {
    thread::spawn(move || {
        let mut last_fired = None;
        loop {
            let now = Local::now();

            match get_alarm_time(app.clone()) {
                Ok(time_str) => {
                    let parts: Vec<&str> = time_str.split(':').collect();
                    if parts.len() == 2 {
                        if let (Ok(hours), Ok(minutes)) =
                            (parts[0].parse::<u32>(), parts[1].parse::<u32>())
                        {
                            if alarm_due(now, hours, minutes, last_fired) {
                                last_fired = Some(now.date_naive());
                                match get_url(app.clone()) {
                                    Ok(Some(url)) if !url.trim().is_empty() => {
                                        match tauri::Url::parse(&url) {
                                            Ok(parsed)
                                                if matches!(parsed.scheme(), "http" | "https") =>
                                            {
                                                if let Err(error) =
                                                    app.opener().open_url(url, None::<&str>)
                                                {
                                                    eprintln!(
                                                        "Failed to open the alarm URL: {error}"
                                                    );
                                                }

                                                if let Err(error) =
                                                    open_screen_overlays(app.clone())
                                                {
                                                    eprintln!(
                                                        "Failed to show alarm overlays: {error}"
                                                    );
                                                }
                                            }
                                            _ => {
                                                eprintln!(
                                                    "Failed to open the alarm URL: expected an HTTP or HTTPS URL"
                                                )
                                            }
                                        }
                                    }
                                    Ok(_) => {}
                                    Err(error) => {
                                        eprintln!("Failed to read the alarm URL: {error}")
                                    }
                                }
                            }
                        }
                    }
                }
                Err(error) => eprintln!("Failed to read the alarm time: {error}"),
            }

            thread::sleep(Duration::from_millis(500));
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if !args.iter().any(|arg| arg == "--autostart") {
                show_window(app);
            }
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg("--autostart")
                .build(),
        )
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .manage(AlarmChallenge::default())
        .invoke_handler(tauri::generate_handler![
            save_url,
            get_url,
            save_alarm_time,
            get_alarm_time,
            get_challenge,
            answer_challenge
        ])
        .setup(|app| {
            let show = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            let mut tray = TrayIconBuilder::new()
                .tooltip("Alarm")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => show_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            if std::env::args().any(|arg| arg == "--autostart") {
                if let Some(window) = app.get_webview_window("main") {
                    window.hide()?;
                }
            }
            if let Err(error) = app.autolaunch().enable() {
                eprintln!("Failed to enable launch at sign-in: {error}");
            }
            start_scheduler(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if window.label() == "main" {
                    if let Err(error) = window.hide() {
                        eprintln!("Failed to hide the alarm window: {error}");
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{LocalResult, TimeZone};

    #[test]
    fn challenge_requires_the_correct_sum() {
        let problem = MathProblem {
            left: 17,
            right: 28,
        };
        assert!(!problem.is_correct(44));
        assert!(problem.is_correct(45));
        assert!(!problem.is_correct(46));
    }

    fn time(hour: u32, minute: u32, second: u32) -> DateTime<Local> {
        match Local.with_ymd_and_hms(2026, 12, 3, hour, minute, second) {
            LocalResult::Single(time) => time,
            _ => panic!("test date is not a unique local time"),
        }
    }

    #[test]
    fn fires_once_at_configured_time_and_skips_missed_time() {
        let eight = time(8, 0, 0);
        assert!(!alarm_due(time(7, 59, 59), 8, 0, None));
        assert!(alarm_due(eight, 8, 0, None));
        assert!(!alarm_due(eight, 8, 0, Some(eight.date_naive())));
        assert!(!alarm_due(time(8, 0, 1), 8, 0, None));
    }

    #[test]
    fn respects_different_alarm_times() {
        let three_pm = time(15, 30, 0);
        assert!(!alarm_due(time(15, 29, 59), 15, 30, None));
        assert!(alarm_due(three_pm, 15, 30, None));
        assert!(!alarm_due(time(15, 31, 0), 15, 30, None));
        assert!(!alarm_due(three_pm, 8, 0, None));
    }
}
