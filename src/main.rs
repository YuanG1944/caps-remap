use lazy_static::lazy_static;
use rdev::{Event, EventType, Key, grab, simulate};
use std::collections::HashMap;
use std::process::Command;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
enum MacroAction {
    Simple(Key),
    RawCode(u32),
}

struct AppState {
    mode_active: bool,
    active_remaps: HashMap<Key, MacroAction>,

    press_start_time: Option<Instant>,
    is_navigation_used: bool,
}

lazy_static! {
    static ref STATE: Mutex<AppState> = Mutex::new(AppState {
        mode_active: false,
        active_remaps: HashMap::new(),
        press_start_time: None,
        is_navigation_used: false,
    });
}

const MAGIC_KEY_CODE: u32 = 80;

const RAW_HOME: u32 = 115;
const RAW_END: u32 = 119;
const RAW_PAGEUP: u32 = 116;
const RAW_PAGEDOWN: u32 = 121;
const RAW_CAPSLOCK: u32 = 57;

fn main() {
    apply_caps_remap(true);

    ctrlc::set_handler(move || {
        apply_caps_remap(false);
        std::process::exit(0);
    })
    .expect("Error setting Ctrl-C handler");

    if let Err(error) = grab(callback) {
        println!("Error: {:?}", error);
    }
}

fn callback(event: Event) -> Option<Event> {
    let mut state = match STATE.lock() {
        Ok(s) => s,
        Err(_) => return Some(event),
    };

    match event.event_type {
        EventType::KeyPress(Key::Unknown(code)) if code == MAGIC_KEY_CODE => {
            if !state.mode_active {
                state.mode_active = true;
                state.press_start_time = Some(Instant::now());
                state.is_navigation_used = false;
            }
            return None;
        }

        EventType::KeyRelease(Key::Unknown(code)) if code == MAGIC_KEY_CODE => {
            state.mode_active = false;

            for (_, action) in state.active_remaps.iter() {
                match action {
                    MacroAction::Simple(target) => {
                        let _ = simulate(&EventType::KeyRelease(*target));
                    }
                    MacroAction::RawCode(code) => {
                        let _ = simulate(&EventType::KeyRelease(Key::Unknown(*code)));
                    }
                }
            }
            state.active_remaps.clear();

            if !state.is_navigation_used {
                if let Some(start) = state.press_start_time {
                    if start.elapsed() < Duration::from_millis(250) {
                        println!("⚡️ 检测到短按 -> 切换大小写");
                        trigger_real_caps_lock();
                    }
                }
            }

            state.press_start_time = None;
            return None;
        }

        // --- 3. 其他键 按下 ---
        EventType::KeyPress(key) => {
            if state.mode_active {
                if let Some(action) = get_mapping(key) {
                    state.is_navigation_used = true;

                    state.active_remaps.insert(key, action);
                    match action {
                        MacroAction::Simple(target) => {
                            let _ = simulate(&EventType::KeyPress(target));
                        }
                        MacroAction::RawCode(code) => {
                            let _ = simulate(&EventType::KeyPress(Key::Unknown(code)));
                        }
                    }
                    return None;
                }
            }
        }

        EventType::KeyRelease(key) => {
            if state.active_remaps.contains_key(&key) {
                if let Some(action) = state.active_remaps.remove(&key) {
                    match action {
                        MacroAction::Simple(target) => {
                            let _ = simulate(&EventType::KeyRelease(target));
                        }
                        MacroAction::RawCode(code) => {
                            let _ = simulate(&EventType::KeyRelease(Key::Unknown(code)));
                        }
                    }
                    return None;
                }
            }
        }

        _ => {}
    }

    Some(event)
}

fn get_mapping(key: Key) -> Option<MacroAction> {
    match key {
        Key::KeyW => Some(MacroAction::Simple(Key::UpArrow)),
        Key::KeyA => Some(MacroAction::Simple(Key::LeftArrow)),
        Key::KeyS => Some(MacroAction::Simple(Key::DownArrow)),
        Key::KeyD => Some(MacroAction::Simple(Key::RightArrow)),

        Key::KeyQ => Some(MacroAction::RawCode(RAW_HOME)),
        Key::KeyE => Some(MacroAction::RawCode(RAW_END)),
        Key::KeyR => Some(MacroAction::RawCode(RAW_PAGEUP)),
        Key::KeyF => Some(MacroAction::RawCode(RAW_PAGEDOWN)),

        _ => None,
    }
}

fn trigger_real_caps_lock() {
    apply_caps_remap(false);

    thread::sleep(Duration::from_millis(50));

    let _ = simulate(&EventType::KeyPress(Key::Unknown(RAW_CAPSLOCK)));
    thread::sleep(Duration::from_millis(150));
    let _ = simulate(&EventType::KeyRelease(Key::Unknown(RAW_CAPSLOCK)));

    apply_caps_remap(true);
}

fn apply_caps_remap(enable: bool) {
    let mapping = if enable {
        r#"{"UserKeyMapping":[{"HIDKeyboardModifierMappingSrc":0x700000039,"HIDKeyboardModifierMappingDst":0x70000006E}]}"#
    } else {
        r#"{"UserKeyMapping":[]}"#
    };

    let _ = Command::new("hidutil")
        .arg("property")
        .arg("--set")
        .arg(mapping)
        .output();
}
