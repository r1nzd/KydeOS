
use std::process::Command;

use std::sync::atomic::{AtomicBool, Ordering};

use std::sync::{Mutex, Once};

use std::time::Duration;



#[derive(Clone, Debug, Default)]

pub struct State {

    pub internet: Option<bool>,

    pub bluetooth: Option<bool>,

    pub saver: Option<bool>,

    pub dnd: bool,

    pub dark: bool,

    pub volume: Option<u8>,

    pub brightness: Option<u8>,

    pub battery: Option<u8>,

}



static STATE: Mutex<Option<State>> = Mutex::new(None);

static DND: AtomicBool = AtomicBool::new(false);

static DARK: AtomicBool = AtomicBool::new(false);

static START: Once = Once::new();



pub fn dark() -> bool {

    DARK.load(Ordering::Relaxed)

}



pub fn wallpaper_variant(dark: bool) -> &'static str {

    if !dark {

        crate::backend::scene::wallpaper_path()

    } else if std::path::Path::new("/usr/share/kydeos/wallpaper-dark.png").exists() {

        "/usr/share/kydeos/wallpaper-dark.png"

    } else {

        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/wallpaper-dark.png")

    }

}



fn output(program: &str, args: &[&str]) -> Option<String> {

    let result = Command::new(program).args(args).env("LC_ALL", "C").output().ok()?;

    result.status.success().then(|| String::from_utf8_lossy(&result.stdout).trim().to_string())

}



fn entries(path: &str) -> Vec<std::path::PathBuf> {

    std::fs::read_dir(path).map(|dir| dir.flatten().map(|entry| entry.path()).collect()).unwrap_or_default()

}



fn field(path: &std::path::Path, name: &str) -> Option<String> {

    std::fs::read_to_string(path.join(name)).ok().map(|value| value.trim().to_string())

}



fn read() -> State {

    let volume = output("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"])

        .and_then(|text| text.split_whitespace().nth(1).and_then(|value| value.parse::<f32>().ok()))

        .map(|value| (value * 100.0).round().min(100.0) as u8);

    let brightness = entries("/sys/class/backlight").first().and_then(|path| {

        let now: f32 = field(path, "brightness")?.parse().ok()?;

        let max: f32 = field(path, "max_brightness")?.parse().ok()?;

        Some((now / max * 100.0).round() as u8)

    });

    let battery = entries("/sys/class/power_supply")

        .iter()

        .find(|path| field(path, "type").as_deref() == Some("Battery"))

        .and_then(|path| field(path, "capacity")?.parse().ok());

    let bluetooth = entries("/sys/class/rfkill")

        .iter()

        .find(|path| field(path, "type").as_deref() == Some("bluetooth"))

        .map(|path| field(path, "soft").as_deref() == Some("0"));

    State {

        internet: output("nmcli", &["-t", "-f", "STATE", "general"]).map(|text| text.starts_with("connected")),

        bluetooth,

        saver: output("powerprofilesctl", &["get"]).map(|text| text == "power-saver"),

        dnd: DND.load(Ordering::Relaxed),

        dark: dark(),

        volume,

        brightness,

        battery,

    }

}



fn refresh() {

    let fresh = read();

    if let Ok(mut state) = STATE.lock() {

        *state = Some(fresh);

    }

}



pub fn state() -> State {

    START.call_once(|| {

        std::thread::spawn(|| loop {

            refresh();

            std::thread::sleep(Duration::from_secs(2));

        });

    });

    STATE.lock().ok().and_then(|state| state.clone()).unwrap_or_default()

}



pub fn act(action: &str, fraction: f32) {

    let current = state();

    let percent = (((fraction * 375.0 - 2.0) / 371.0).clamp(0.0, 1.0) * 100.0).round() as u8;

    let command: Option<(&str, Vec<String>)> = match action {

        "internet" => current.internet.map(|on| ("nmcli", vec!["networking".into(), if on { "off" } else { "on" }.into()])),

        "bluetooth" => current.bluetooth.map(|on| ("rfkill", vec![if on { "block" } else { "unblock" }.into(), "bluetooth".into()])),

        "saver" => current.saver.map(|on| ("powerprofilesctl", vec!["set".into(), if on { "balanced" } else { "power-saver" }.into()])),

        "volume" => Some(("wpctl", vec!["set-volume".into(), "@DEFAULT_AUDIO_SINK@".into(), format!("{percent}%")])),

        "brightness" => Some(("brightnessctl", vec!["set".into(), format!("{}%", percent.max(5))])),

        "dnd" => {

            DND.fetch_xor(true, Ordering::Relaxed);

            None

        }

        "dark" => {

            DARK.fetch_xor(true, Ordering::Relaxed);

            None

        }

        _ => return,

    };

    std::thread::spawn(move || {

        if let Some((program, args)) = command {

            if let Err(err) = Command::new(program).args(args).status() {

                tracing::warn!("Failed to run {}: {}", program, err);

            }

        }

        refresh();

    });

}




static DRAG: Mutex<Option<(usize, i32, i32)>> = Mutex::new(None);

static PENDING: Mutex<[Option<u8>; 2]> = Mutex::new([None, None]);

static BUSY: AtomicBool = AtomicBool::new(false);



pub fn begin_drag(action: &str, left: i32, width: i32, x: f64) -> bool {

    let index = match action {

        "volume" => 0,

        "brightness" => 1,

        _ => return false,

    };

    if let Ok(mut drag) = DRAG.lock() {

        *drag = Some((index, left, width));

    }

    drag_to(x);

    true

}



pub fn drag_to(x: f64) {

    let Some((index, left, width)) = DRAG.lock().ok().and_then(|drag| *drag) else { return };

    let fraction = ((x - left as f64) / width.max(1) as f64) as f32;

    let percent = (((fraction * 375.0 - 2.0) / 371.0).clamp(0.0, 1.0) * 100.0).round() as u8;

    if let Ok(mut state) = STATE.lock() {

        let Some(state) = state.as_mut() else { return };

        let target = if index == 0 { &mut state.volume } else { &mut state.brightness };

        if target.is_none() || *target == Some(percent) {

            return;

        }

        *target = Some(percent);

    }

    if let Ok(mut pending) = PENDING.lock() {

        pending[index] = Some(percent);

    }

    if !BUSY.swap(true, Ordering::SeqCst) {

        std::thread::spawn(apply_pending);

    }

}



pub fn end_drag() {

    if let Ok(mut drag) = DRAG.lock() {

        *drag = None;

    }

}



fn apply_pending() {

    loop {

        let next = PENDING.lock().ok().and_then(|mut pending| pending.iter_mut().enumerate().find_map(|(index, value)| value.take().map(|value| (index, value))));

        match next {

            Some((0, percent)) => {

                output("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{percent}%")]);

            }

            Some((_, percent)) => {

                output("brightnessctl", &["set", &format!("{}%", percent.max(5))]);

            }

            None => {

                BUSY.store(false, Ordering::SeqCst);

                let more = PENDING.lock().map(|pending| pending.iter().any(Option::is_some)).unwrap_or(false);

                if !more || BUSY.swap(true, Ordering::SeqCst) {

                    break;

                }

            }

        }

    }

}

