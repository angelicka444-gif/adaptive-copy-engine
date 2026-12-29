use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
#[cfg(windows)]
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HotkeySettings {
    pub intercept_ctrl: bool,
    pub custom_enabled: bool,
    pub copy_key: String,
    pub paste_key: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            intercept_ctrl: false,
            custom_enabled: true,
            copy_key: "Alt+C".to_owned(),
            paste_key: "Alt+V".to_owned(),
        }
    }
}

impl HotkeySettings {
    fn settings_path() -> Option<PathBuf> {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("ACE").join("settings.ini"))
    }

    pub fn load() -> Self {
        let mut settings = Self::default();
        let Some(path) = Self::settings_path() else {
            return settings;
        };
        let Ok(contents) = std::fs::read_to_string(path) else {
            return settings;
        };
        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "intercept_ctrl" => settings.intercept_ctrl = value.trim() == "true",
                "custom_enabled" => settings.custom_enabled = value.trim() == "true",
                "copy_key" => {
                    settings.copy_key = canonical_hotkey(value).unwrap_or(settings.copy_key)
                }
                "paste_key" => {
                    settings.paste_key = canonical_hotkey(value).unwrap_or(settings.paste_key)
                }
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::settings_path()
            .ok_or_else(|| "Переменная APPDATA недоступна; настройки не сохранены.".to_owned())?;
        let copy = canonical_hotkey(&self.copy_key).ok_or_else(|| {
            "Сочетание копирования задано неверно. Пример: Alt+C или Ctrl+Shift+C.".to_owned()
        })?;
        let paste = canonical_hotkey(&self.paste_key).ok_or_else(|| {
            "Сочетание вставки задано неверно. Пример: Alt+V или Ctrl+Shift+V.".to_owned()
        })?;
        if self.custom_enabled && parse_hotkey(&copy) == parse_hotkey(&paste) {
            return Err("Сочетания копирования и вставки должны отличаться.".to_owned());
        }
        let parent = path
            .parent()
            .ok_or_else(|| "Не удалось определить папку настроек.".to_owned())?;
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Не удалось создать папку настроек: {e}"))?;
        let content = format!(
            "intercept_ctrl={}\ncustom_enabled={}\ncopy_key={}\npaste_key={}\n",
            self.intercept_ctrl, self.custom_enabled, copy, paste
        );
        std::fs::write(path, content).map_err(|e| format!("Не удалось сохранить настройки: {e}"))
    }
}

fn parse_hotkey(value: &str) -> Option<(u32, u32)> {
    let compact = value
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    if compact.is_empty() {
        return None;
    }
    // Older releases stored only "C"/"V"; preserve their Alt+C/Alt+V meaning.
    let expanded = if compact.contains('+') {
        compact
    } else {
        format!("Alt+{compact}")
    };
    let parts = expanded.split('+').collect::<Vec<_>>();
    if parts.len() < 2 || parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    let mut modifiers = 0u32;
    for modifier in &parts[..parts.len() - 1] {
        let flag = match modifier.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => 0x0002,
            "alt" => 0x0001,
            "shift" => 0x0004,
            "win" | "windows" => 0x0008,
            _ => return None,
        };
        if modifiers & flag != 0 {
            return None;
        }
        modifiers |= flag;
    }
    let key = parts[parts.len() - 1].to_ascii_uppercase();
    let virtual_key = if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() {
        key.as_bytes()[0] as u32
    } else {
        let number = key.strip_prefix('F')?.parse::<u32>().ok()?;
        if (1..=24).contains(&number) {
            0x70 + number - 1
        } else {
            return None;
        }
    };
    Some((modifiers, virtual_key))
}

fn canonical_hotkey(value: &str) -> Option<String> {
    let (modifiers, key) = parse_hotkey(value)?;
    let mut parts = Vec::<String>::new();
    if modifiers & 0x0002 != 0 {
        parts.push("Ctrl".to_owned());
    }
    if modifiers & 0x0001 != 0 {
        parts.push("Alt".to_owned());
    }
    if modifiers & 0x0004 != 0 {
        parts.push("Shift".to_owned());
    }
    if modifiers & 0x0008 != 0 {
        parts.push("Win".to_owned());
    }
    let key_name = if (0x41..=0x5a).contains(&key) || (0x30..=0x39).contains(&key) {
        char::from_u32(key)?.to_string()
    } else if (0x70..=0x87).contains(&key) {
        format!("F{}", key - 0x70 + 1)
    } else {
        return None;
    };
    parts.push(key_name);
    Some(parts.join("+"))
}

#[derive(Debug)]
pub enum HotkeyEvent {
    Status(String),
    CopyResult(Result<Vec<PathBuf>, String>),
    PasteResult(Result<Vec<PathBuf>, String>),
}

enum Command {
    Configure(HotkeySettings),
}

pub struct HotkeyRuntime {
    command_tx: Sender<Command>,
    event_rx: Receiver<HotkeyEvent>,
    stop: Arc<AtomicBool>,
    repaint_context: Arc<Mutex<Option<eframe::egui::Context>>>,
    thread: Option<JoinHandle<()>>,
}

impl HotkeyRuntime {
    pub fn start(settings: HotkeySettings) -> Self {
        let (command_tx, command_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let repaint_context = Arc::new(Mutex::new(None));
        let thread_repaint_context = Arc::clone(&repaint_context);
        let fallback_events = event_tx.clone();
        let thread = match thread::Builder::new()
            .name("ace-global-hotkeys".to_owned())
            .spawn(move || {
                hotkey_thread(
                    settings,
                    command_rx,
                    event_tx,
                    thread_stop,
                    thread_repaint_context,
                )
            }) {
            Ok(thread) => Some(thread),
            Err(error) => {
                let _ = fallback_events.send(HotkeyEvent::Status(format!(
                    "Не удалось запустить поток горячих клавиш: {error}"
                )));
                None
            }
        };
        Self {
            command_tx,
            event_rx,
            stop,
            repaint_context,
            thread,
        }
    }

    pub fn configure(&self, settings: HotkeySettings) {
        let _ = self.command_tx.send(Command::Configure(settings));
    }

    pub fn set_repaint_context(&self, context: eframe::egui::Context) {
        let mut current = self
            .repaint_context
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *current = Some(context);
    }

    pub fn try_recv(&self) -> Option<HotkeyEvent> {
        self.event_rx.try_recv().ok()
    }
}

impl Drop for HotkeyRuntime {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Runs the real global Alt+V registration and event path against the current
/// CF_HDROP clipboard. Used by the Windows release smoke test.
pub fn probe_alt_v_with_clipboard() -> Result<Vec<PathBuf>, String> {
    let runtime = HotkeyRuntime::start(HotkeySettings::default());
    let registration_deadline = Instant::now() + Duration::from_secs(3);
    let mut registered = false;
    while Instant::now() < registration_deadline {
        if let Some(event) = runtime.try_recv() {
            match event {
                HotkeyEvent::Status(status) if status.contains("зарегистрировано 2") =>
                {
                    registered = true;
                    break;
                }
                HotkeyEvent::Status(status) if status.contains("не активировано") => {
                    return Err(format!("Alt+V registration failed: {status}"));
                }
                _ => {}
            }
        }
        thread::sleep(Duration::from_millis(10));
    }
    if !registered {
        return Err("Alt+C and Alt+V were not both registered within 3 seconds.".to_owned());
    }

    // Inject the exact default chord after registration. The hotkey thread
    // waits for key release before reading CF_HDROP, just as it does at runtime.
    inject_default_alt_v();

    let dispatch_deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < dispatch_deadline {
        if let Some(event) = runtime.try_recv() {
            match event {
                HotkeyEvent::PasteResult(Ok(paths)) if !paths.is_empty() => return Ok(paths),
                HotkeyEvent::PasteResult(Ok(_)) => {
                    return Err("Alt+V fired but returned an empty CF_HDROP list.".to_owned());
                }
                HotkeyEvent::PasteResult(Err(error)) => {
                    return Err(format!("Alt+V fired but failed to read CF_HDROP: {error}"));
                }
                _ => {}
            }
        }
        thread::sleep(Duration::from_millis(10));
    }

    Err("Alt+V was registered but did not dispatch a PasteResult event.".to_owned())
}

#[cfg(windows)]
pub fn inject_default_alt_v() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::keybd_event;
    unsafe {
        keybd_event(0x12, 0, 0, 0); // Alt down
        keybd_event(0x56, 0, 0, 0); // V down
        keybd_event(0x56, 0, 0x0002, 0); // V up
        keybd_event(0x12, 0, 0x0002, 0); // Alt up
    }
}

#[cfg(windows)]
fn register_one(
    id: i32,
    modifiers: u32,
    key: Option<u32>,
    label: &str,
    registered: &mut Vec<i32>,
    failures: &mut Vec<String>,
) {
    let Some(key) = key else {
        failures.push(format!(
            "{label}: используйте Ctrl, Alt, Shift или Win вместе с буквой, цифрой либо F1–F24."
        ));
        return;
    };
    let ok = unsafe {
        windows_sys::Win32::UI::Input::KeyboardAndMouse::RegisterHotKey(
            std::ptr::null_mut(),
            id,
            modifiers | 0x4000,
            key,
        )
    };
    if ok != 0 {
        registered.push(id);
    } else {
        failures.push(format!(
            "{label}: сочетание занято или зарезервировано Windows."
        ));
    }
}

#[cfg(windows)]
fn register_hotkeys(
    current: &HotkeySettings,
    registered: &mut Vec<i32>,
    events: &Sender<HotkeyEvent>,
) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;
    for id in registered.drain(..) {
        unsafe {
            UnregisterHotKey(std::ptr::null_mut(), id);
        }
    }

    let mut failures = Vec::new();
    if current.intercept_ctrl {
        register_one(1, 0x0002, Some(0x43), "Ctrl+C", registered, &mut failures);
        register_one(2, 0x0002, Some(0x56), "Ctrl+V", registered, &mut failures);
    }

    if current.custom_enabled {
        let mut copy = parse_hotkey(&current.copy_key);
        let mut paste = parse_hotkey(&current.paste_key);
        if copy.is_some() && copy == paste {
            failures.push(
                "Сочетания копирования и вставки совпадают; оба не зарегистрированы.".to_owned(),
            );
            copy = None;
            paste = None;
        }
        if current.intercept_ctrl {
            if copy == Some((0x0002, 0x43)) || copy == Some((0x0002, 0x56)) {
                failures.push(
                    "Пользовательское сочетание копирования конфликтует с перехватом Ctrl+C/Ctrl+V."
                        .to_owned(),
                );
                copy = None;
            }
            if paste == Some((0x0002, 0x43)) || paste == Some((0x0002, 0x56)) {
                failures.push(
                    "Пользовательское сочетание вставки конфликтует с перехватом Ctrl+C/Ctrl+V."
                        .to_owned(),
                );
                paste = None;
            }
        }
        register_one(
            3,
            copy.map(|value| value.0).unwrap_or(0),
            copy.map(|value| value.1),
            &format!("Копировать ({})", current.copy_key),
            registered,
            &mut failures,
        );
        register_one(
            4,
            paste.map(|value| value.0).unwrap_or(0),
            paste.map(|value| value.1),
            &format!("Вставить ({})", current.paste_key),
            registered,
            &mut failures,
        );
    }

    let active = registered.len();
    let mut status = format!("Глобальные сочетания ACE: зарегистрировано {active}.");
    if !failures.is_empty() {
        status.push_str(" Не активировано: ");
        status.push_str(&failures.join(" "));
    }
    let _ = events.send(HotkeyEvent::Status(status));
}

#[cfg(windows)]
fn temporarily_unregister(id: i32, registered: &mut Vec<i32>) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;
    if !registered.contains(&id) {
        return false;
    }
    unsafe {
        UnregisterHotKey(std::ptr::null_mut(), id);
    }
    registered.retain(|registered_id| *registered_id != id);
    true
}

#[cfg(windows)]
fn restore_registered_shortcut(
    id: i32,
    modifiers: u32,
    key: u32,
    label: &str,
    registered: &mut Vec<i32>,
    events: &Sender<HotkeyEvent>,
) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::RegisterHotKey;
    let restored = unsafe { RegisterHotKey(std::ptr::null_mut(), id, modifiers | 0x4000, key) };
    if restored != 0 {
        registered.push(id);
    } else {
        let _ = events.send(HotkeyEvent::Status(format!(
            "{label}: не удалось повторно зарегистрировать сочетание после передачи команды Windows."
        )));
    }
}

#[cfg(windows)]
fn restore_ctrl_hotkey(id: i32, registered: &mut Vec<i32>, events: &Sender<HotkeyEvent>) {
    let (key, label) = match id {
        1 => (0x43, "Ctrl+C"),
        2 => (0x56, "Ctrl+V"),
        _ => return,
    };
    restore_registered_shortcut(id, 0x0002, key, label, registered, events);
}

#[cfg(windows)]
fn send_standard_shortcut(modifiers: u32, key: u32) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::keybd_event;
    let mut held_modifiers = Vec::new();
    if modifiers & 0x0002 != 0 {
        held_modifiers.push(0x11);
    }
    if modifiers & 0x0001 != 0 {
        held_modifiers.push(0x12);
    }
    if modifiers & 0x0004 != 0 {
        held_modifiers.push(0x10);
    }
    if modifiers & 0x0008 != 0 {
        held_modifiers.push(0x5b);
    }

    unsafe {
        for modifier in &held_modifiers {
            keybd_event(*modifier, 0, 0, 0);
        }
        keybd_event(key as u8, 0, 0, 0);
        keybd_event(key as u8, 0, 0x0002, 0);
        for modifier in held_modifiers.iter().rev() {
            keybd_event(*modifier, 0, 0x0002, 0);
        }
    }
}

#[cfg(windows)]
fn send_standard_ctrl_key(key: u8) {
    send_standard_shortcut(0x0002, u32::from(key));
}

#[cfg(windows)]
fn foreground_is_explorer() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow};
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return false;
    }
    let mut class_name = [0u16; 128];
    let length = unsafe { GetClassNameW(hwnd, class_name.as_mut_ptr(), class_name.len() as i32) };
    let class = String::from_utf16_lossy(&class_name[..length.max(0) as usize]);
    matches!(
        class.as_str(),
        "CabinetWClass" | "ExploreWClass" | "Progman" | "WorkerW"
    )
}

#[cfg(windows)]
fn wait_for_shortcut_release(
    id: i32,
    settings: &HotkeySettings,
    events: &Sender<HotkeyEvent>,
) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

    let shortcut = match id {
        1 => Some((0x0002, 0x43)),
        2 => Some((0x0002, 0x56)),
        3 if settings.custom_enabled => parse_hotkey(&settings.copy_key),
        4 if settings.custom_enabled => parse_hotkey(&settings.paste_key),
        _ => None,
    };
    let Some((modifiers, key)) = shortcut else {
        return false;
    };

    let mut keys = vec![key as i32];
    if modifiers & 0x0002 != 0 {
        keys.push(0x11);
    }
    if modifiers & 0x0001 != 0 {
        keys.push(0x12);
    }
    if modifiers & 0x0004 != 0 {
        keys.push(0x10);
    }
    if modifiers & 0x0008 != 0 {
        keys.push(0x5b);
        keys.push(0x5c);
    }

    let deadline = Instant::now() + Duration::from_millis(900);
    loop {
        let any_down = keys.iter().any(|key| unsafe { GetAsyncKeyState(*key) } < 0);
        if !any_down {
            return true;
        }
        if Instant::now() >= deadline {
            let _ = events.send(HotkeyEvent::Status(
                "Горячая клавиша не выполнена: отпустите все клавиши сочетания.".to_owned(),
            ));
            return false;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn wake_egui(context: &Arc<Mutex<Option<eframe::egui::Context>>>) {
    let context = context
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    if let Some(context) = context {
        context.request_repaint();
    }
}

#[cfg(windows)]
fn hotkey_thread(
    mut settings: HotkeySettings,
    commands: Receiver<Command>,
    events: Sender<HotkeyEvent>,
    stop: Arc<AtomicBool>,
    repaint_context: Arc<Mutex<Option<eframe::egui::Context>>>,
) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, PM_REMOVE, PeekMessageW, WM_HOTKEY};

    let mut message = unsafe { std::mem::zeroed::<MSG>() };
    unsafe {
        PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE);
    }
    let mut registered: Vec<i32> = Vec::new();
    register_hotkeys(&settings, &mut registered, &events);

    while !stop.load(Ordering::Acquire) {
        while let Ok(command) = commands.try_recv() {
            match command {
                Command::Configure(next) => {
                    settings = next;
                    register_hotkeys(&settings, &mut registered, &events);
                    wake_egui(&repaint_context);
                }
            }
        }
        while unsafe { PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            if message.message != WM_HOTKEY {
                continue;
            }
            let id = message.wParam as i32;
            if !wait_for_shortcut_release(id, &settings, &events) {
                wake_egui(&repaint_context);
                continue;
            }
            match id {
                1 | 3 => {
                    let shortcut = if id == 1 {
                        Some((0x0002, 0x43))
                    } else {
                        parse_hotkey(&settings.copy_key)
                    };
                    let Some((modifiers, key)) = shortcut else {
                        continue;
                    };
                    let was_registered = temporarily_unregister(id, &mut registered);
                    let ctrl_copy_was_registered = if id == 3 {
                        // Explorer selection capture injects Ctrl+C. Suspend the optional
                        // Ctrl+C handler too, otherwise it would recursively capture itself.
                        temporarily_unregister(1, &mut registered)
                    } else {
                        false
                    };
                    if foreground_is_explorer() {
                        let result = capture_explorer_selection();
                        let failed = result.is_err();
                        let _ = events.send(HotkeyEvent::CopyResult(result));
                        if failed && id == 3 {
                            // No selected files: leave the original application shortcut intact.
                            send_standard_shortcut(modifiers, key);
                        }
                    } else {
                        // Outside Explorer, Alt+C / custom Ctrl+X etc. retains its native meaning.
                        send_standard_shortcut(modifiers, key);
                    }
                    if ctrl_copy_was_registered {
                        restore_ctrl_hotkey(1, &mut registered, &events);
                    }
                    if was_registered {
                        let label = if id == 1 {
                            "Ctrl+C"
                        } else {
                            "Копировать"
                        };
                        restore_registered_shortcut(
                            id,
                            modifiers,
                            key,
                            label,
                            &mut registered,
                            &events,
                        );
                    }
                }
                2 => {
                    // Text clipboard content is left to the focused Windows application.
                    let ctrl_paste_was_registered = temporarily_unregister(2, &mut registered);
                    match read_file_drop_clipboard_with_retry() {
                        Ok(paths) => {
                            let _ = events.send(HotkeyEvent::PasteResult(Ok(paths)));
                        }
                        Err(error) => {
                            let _ = events.send(HotkeyEvent::PasteResult(Err(error)));
                            send_standard_ctrl_key(0x56);
                        }
                    }
                    if ctrl_paste_was_registered {
                        restore_ctrl_hotkey(2, &mut registered, &events);
                    }
                }
                4 => {
                    let Some((modifiers, key)) = parse_hotkey(&settings.paste_key) else {
                        continue;
                    };
                    let was_registered = temporarily_unregister(4, &mut registered);
                    match read_file_drop_clipboard_with_retry() {
                        Ok(paths) => {
                            let _ = events.send(HotkeyEvent::PasteResult(Ok(paths)));
                        }
                        Err(error) => {
                            // Text clipboard or an unrelated app: report why ACE
                            // did not start a copy, then preserve the native shortcut.
                            let _ = events.send(HotkeyEvent::PasteResult(Err(error)));
                            send_standard_shortcut(modifiers, key);
                        }
                    }
                    if was_registered {
                        restore_registered_shortcut(
                            4,
                            modifiers,
                            key,
                            "Вставить",
                            &mut registered,
                            &events,
                        );
                    }
                }
                _ => {}
            }
            // mpsc::Receiver does not wake eframe's event loop. Explicitly ask
            // egui to render the newly queued Copy/Paste/Status result now.
            wake_egui(&repaint_context);
        }
        thread::sleep(Duration::from_millis(12));
    }
    for id in registered {
        unsafe {
            UnregisterHotKey(std::ptr::null_mut(), id);
        }
    }
}

#[cfg(not(windows))]
fn hotkey_thread(
    _settings: HotkeySettings,
    _commands: Receiver<Command>,
    events: Sender<HotkeyEvent>,
    stop: Arc<AtomicBool>,
    _repaint_context: Arc<Mutex<Option<eframe::egui::Context>>>,
) {
    while !stop.load(Ordering::Acquire) {
        thread::sleep(Duration::from_millis(50));
    }
    let _ = events.send(HotkeyEvent::Status(
        "Глобальные горячие клавиши доступны только в Windows.".to_owned(),
    ));
}

#[cfg(windows)]
fn capture_explorer_selection() -> Result<Vec<PathBuf>, String> {
    use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow};
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return Err("Нет активного окна Проводника.".to_owned());
    }
    let mut class_name = [0u16; 128];
    let length = unsafe { GetClassNameW(hwnd, class_name.as_mut_ptr(), class_name.len() as i32) };
    let class = String::from_utf16_lossy(&class_name[..length.max(0) as usize]);
    if !matches!(
        class.as_str(),
        "CabinetWClass" | "ExploreWClass" | "Progman" | "WorkerW"
    ) {
        return Err("Ctrl+C перехвачен, но активное окно не является Проводником.".to_owned());
    }

    // Keep the user's existing clipboard when Explorer has no selected items.
    let sequence_before = unsafe { GetClipboardSequenceNumber() };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::keybd_event;
    unsafe {
        keybd_event(0x11, 0, 0, 0);
        keybd_event(0x43, 0, 0, 0);
        keybd_event(0x43, 0, 0x0002, 0);
        keybd_event(0x11, 0, 0x0002, 0);
    }
    let deadline = Instant::now() + Duration::from_millis(700);
    while Instant::now() < deadline {
        if unsafe { GetForegroundWindow() } != hwnd {
            return Err("Фокус Проводника изменился до получения выделения.".to_owned());
        }
        if unsafe { GetClipboardSequenceNumber() } != sequence_before {
            return read_file_drop_clipboard();
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err(
        "Проводник не обновил список файлов в буфере обмена: возможно, ничего не выделено."
            .to_owned(),
    )
}

#[cfg(windows)]
fn read_file_drop_clipboard() -> Result<Vec<PathBuf>, String> {
    use clipboard_win::{Clipboard, Getter, formats::FileList};
    let _clipboard =
        Clipboard::new_attempts(10).map_err(|e| format!("Буфер обмена занят: {e:?}"))?;
    let mut paths = Vec::<String>::new();
    FileList
        .read_clipboard(&mut paths)
        .map_err(|e| format!("В буфере нет списка файлов: {e:?}"))?;
    let paths = paths
        .into_iter()
        .map(PathBuf::from)
        .filter(|p| p.is_file() || p.is_dir())
        .collect::<Vec<_>>();
    if paths.is_empty() {
        Err("В буфере обмена нет файлов и папок.".to_owned())
    } else {
        Ok(paths)
    }
}

fn read_file_drop_clipboard_with_retry() -> Result<Vec<PathBuf>, String> {
    let mut last_error = None;
    for attempt in 0..12 {
        match read_file_drop_clipboard() {
            Ok(paths) => return Ok(paths),
            Err(error) => {
                last_error = Some(error);
                if attempt < 11 {
                    // Explorer/Office may publish CF_HDROP after the global hotkey
                    // is delivered, or briefly keep the clipboard locked while publishing.
                    thread::sleep(Duration::from_millis(50));
                }
            }
        }
    }
    Err(last_error.unwrap_or_else(|| "В буфере обмена нет списка файлов.".to_owned()))
}

#[cfg(not(windows))]
fn read_file_drop_clipboard() -> Result<Vec<PathBuf>, String> {
    Err("Буфер обмена с файлами доступен только в Windows.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{HotkeySettings, canonical_hotkey, parse_hotkey};

    #[test]
    fn default_alt_v_is_a_valid_global_paste_chord() {
        let settings = HotkeySettings::default();
        assert_eq!(parse_hotkey(&settings.paste_key), Some((0x0001, 0x56)));
    }

    #[test]
    fn defaults_are_ctrl_off_and_alt_c_v_on() {
        let settings = HotkeySettings::default();
        assert!(!settings.intercept_ctrl);
        assert!(settings.custom_enabled);
        assert_eq!(settings.copy_key, "Alt+C");
        assert_eq!(settings.paste_key, "Alt+V");
    }

    #[test]
    fn migrates_legacy_single_key_settings_to_alt_shortcuts() {
        assert_eq!(canonical_hotkey("C").as_deref(), Some("Alt+C"));
        assert_eq!(canonical_hotkey("v").as_deref(), Some("Alt+V"));
    }

    #[test]
    fn accepts_modifier_combinations_and_function_keys() {
        assert_eq!(parse_hotkey("Ctrl+Shift+X"), Some((0x0002 | 0x0004, 0x58)));
        assert_eq!(parse_hotkey("Alt+F12"), Some((0x0001, 0x7b)));
        assert_eq!(
            canonical_hotkey("win+ctrl+f5").as_deref(),
            Some("Ctrl+Win+F5")
        );
    }

    #[test]
    fn rejects_ambiguous_or_unsafe_hotkeys() {
        assert!(parse_hotkey("").is_none());
        assert!(parse_hotkey("A").is_some());
        assert!(parse_hotkey("Ctrl++C").is_none());
        assert!(parse_hotkey("Ctrl+Ctrl+C").is_none());
        assert!(parse_hotkey("C+V").is_none());
        assert!(parse_hotkey("Alt+F25").is_none());
        assert!(parse_hotkey("Ctrl+é").is_none());
    }

    #[test]
    fn canonicalization_is_order_independent() {
        assert_eq!(
            canonical_hotkey("Win+Shift+Ctrl+X").as_deref(),
            Some("Ctrl+Shift+Win+X")
        );
        assert_eq!(
            parse_hotkey("Win+Shift+Ctrl+X"),
            parse_hotkey("Ctrl+Shift+Win+X")
        );
    }
}

#[cfg(all(test, windows))]
mod windows_hotkey_tests {
    use super::{HotkeyEvent, HotkeyRuntime, HotkeySettings};
    use std::thread;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};

    #[test]
    fn pressing_default_alt_v_dispatches_a_paste_result() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::keybd_event;

        let runtime = HotkeyRuntime::start(HotkeySettings::default());
        let registration_deadline = Instant::now() + Duration::from_secs(3);
        let mut registered = false;
        while Instant::now() < registration_deadline {
            if let Some(HotkeyEvent::Status(status)) = runtime.try_recv()
                && status.contains("зарегистрировано 2")
            {
                registered = true;
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(registered, "default Alt+C and Alt+V were not registered");

        // Inject Alt+V as a normal keyboard chord. Whether the test clipboard
        // contains files or text, the event loop must report a PasteResult.
        unsafe {
            keybd_event(0x12, 0, 0, 0); // Alt down
            keybd_event(0x56, 0, 0, 0); // V down
            keybd_event(0x56, 0, 0x0002, 0); // V up
            keybd_event(0x12, 0, 0x0002, 0); // Alt up
        }

        let dispatch_deadline = Instant::now() + Duration::from_secs(3);
        let mut dispatched = false;
        while Instant::now() < dispatch_deadline {
            if matches!(runtime.try_recv(), Some(HotkeyEvent::PasteResult(_))) {
                dispatched = true;
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(dispatched, "Alt+V did not dispatch a paste result");
    }

    #[test]
    fn runtime_unregisters_custom_shortcuts_when_dropped() {
        let settings = HotkeySettings {
            intercept_ctrl: false,
            custom_enabled: true,
            copy_key: "Ctrl+Alt+Shift+F23".to_owned(),
            paste_key: "Ctrl+Alt+Shift+F24".to_owned(),
        };
        let runtime = HotkeyRuntime::start(settings);
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut registered = false;

        while Instant::now() < deadline {
            if let Some(HotkeyEvent::Status(status)) = runtime.try_recv()
                && status.contains("зарегистрировано 2")
            {
                registered = true;
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }

        assert!(
            registered,
            "ACE did not register both custom Windows hotkeys within three seconds"
        );
        drop(runtime);

        let modifiers = 0x0001 | 0x0002 | 0x0004 | 0x4000;
        let copy = unsafe { RegisterHotKey(std::ptr::null_mut(), 20261, modifiers, 0x86) };
        assert_ne!(
            copy, 0,
            "ACE did not release Ctrl+Alt+Shift+F23 on shutdown"
        );

        let paste = unsafe { RegisterHotKey(std::ptr::null_mut(), 20262, modifiers, 0x87) };
        if paste == 0 {
            unsafe {
                UnregisterHotKey(std::ptr::null_mut(), 20261);
            }
            panic!("ACE did not release Ctrl+Alt+Shift+F24 on shutdown");
        }

        unsafe {
            UnregisterHotKey(std::ptr::null_mut(), 20261);
            UnregisterHotKey(std::ptr::null_mut(), 20262);
        }
    }
}
