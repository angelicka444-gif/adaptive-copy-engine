use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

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
            copy_key: "C".to_owned(),
            paste_key: "V".to_owned(),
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
                "copy_key" => settings.copy_key = normalize_key(value).unwrap_or(settings.copy_key),
                "paste_key" => {
                    settings.paste_key = normalize_key(value).unwrap_or(settings.paste_key)
                }
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::settings_path()
            .ok_or_else(|| "Переменная APPDATA недоступна; настройки не сохранены.".to_owned())?;
        let parent = path
            .parent()
            .ok_or_else(|| "Не удалось определить папку настроек.".to_owned())?;
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Не удалось создать папку настроек: {e}"))?;
        let content = format!(
            "intercept_ctrl={}\ncustom_enabled={}\ncopy_key={}\npaste_key={}\n",
            self.intercept_ctrl, self.custom_enabled, self.copy_key, self.paste_key
        );
        std::fs::write(path, content).map_err(|e| format!("Не удалось сохранить настройки: {e}"))
    }
}

fn normalize_key(value: &str) -> Option<String> {
    let value = value.trim().to_ascii_uppercase();
    let valid = value.len() == 1 && value.as_bytes()[0].is_ascii_alphanumeric();
    valid.then_some(value)
}

fn virtual_key(value: &str) -> Option<u32> {
    let value = normalize_key(value)?;
    let byte = value.as_bytes()[0];
    Some(byte as u32)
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
    thread: Option<JoinHandle<()>>,
}

impl HotkeyRuntime {
    pub fn start(settings: HotkeySettings) -> Self {
        let (command_tx, command_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let fallback_events = event_tx.clone();
        let thread = match thread::Builder::new()
            .name("ace-global-hotkeys".to_owned())
            .spawn(move || hotkey_thread(settings, command_rx, event_tx, thread_stop))
        {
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
            thread,
        }
    }

    pub fn configure(&self, settings: HotkeySettings) {
        let _ = self.command_tx.send(Command::Configure(settings));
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
            "{label}: допустимы только латинские буквы и цифры."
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
        let copy = virtual_key(&current.copy_key);
        let paste = virtual_key(&current.paste_key);
        if copy.is_some() && copy == paste {
            failures.push(format!(
                "Alt+{} и Alt+{} не могут использовать одну клавишу.",
                current.copy_key, current.paste_key
            ));
        } else {
            register_one(
                3,
                0x0001,
                copy,
                &format!("Alt+{}", current.copy_key),
                registered,
                &mut failures,
            );
            register_one(
                4,
                0x0001,
                paste,
                &format!("Alt+{}", current.paste_key),
                registered,
                &mut failures,
            );
        }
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
fn hotkey_thread(
    mut settings: HotkeySettings,
    commands: Receiver<Command>,
    events: Sender<HotkeyEvent>,
    stop: Arc<AtomicBool>,
) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MSG, PM_REMOVE, PeekMessageW, WM_HOTKEY,
    };

    let mut message = unsafe { std::mem::zeroed::<MSG>() };
    // Force creation of this thread's message queue before polling it.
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
                }
            }
        }
        while unsafe { PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            if message.message == WM_HOTKEY {
                let id = message.wParam as i32;
                match id {
                    1 | 3 => {
                        // Temporarily release Ctrl+C so the forwarded keystroke reaches Explorer
                        // instead of recursively producing another WM_HOTKEY.
                        let ctrl_was_registered = registered.contains(&1);
                        if ctrl_was_registered {
                            unsafe {
                                UnregisterHotKey(std::ptr::null_mut(), 1);
                            }
                            registered.retain(|registered_id| *registered_id != 1);
                        }
                        let result = capture_explorer_selection();
                        if ctrl_was_registered {
                            let restored = unsafe {
                                RegisterHotKey(std::ptr::null_mut(), 1, 0x0002 | 0x4000, 0x43)
                            };
                            if restored != 0 {
                                registered.push(1);
                            } else {
                                let _ = events.send(HotkeyEvent::Status(
                                    "Ctrl+C не удалось повторно зарегистрировать после передачи команды Проводнику.".to_owned()
                                ));
                            }
                        }
                        let _ = events.send(HotkeyEvent::CopyResult(result));
                    }
                    2 | 4 => {
                        let result = read_file_drop_clipboard();
                        let _ = events.send(HotkeyEvent::PasteResult(result));
                    }
                    _ => {}
                }
            }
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
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard};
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

    // Clear the previous CF_HDROP payload so a no-selection Ctrl+C cannot reuse stale paths.
    if unsafe { OpenClipboard(std::ptr::null_mut()) } == 0 {
        return Err("Не удалось открыть буфер обмена перед чтением выделения.".to_owned());
    }
    let cleared = unsafe { EmptyClipboard() } != 0;
    unsafe {
        CloseClipboard();
    }
    if !cleared {
        return Err("Не удалось очистить старое содержимое буфера обмена.".to_owned());
    }

    use windows_sys::Win32::UI::Input::KeyboardAndMouse::keybd_event;
    unsafe {
        keybd_event(0x11, 0, 0, 0);
        keybd_event(0x43, 0, 0, 0);
        keybd_event(0x43, 0, 0x0002, 0);
        keybd_event(0x11, 0, 0x0002, 0);
    }
    thread::sleep(Duration::from_millis(160));
    read_file_drop_clipboard()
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

#[cfg(not(windows))]
fn read_file_drop_clipboard() -> Result<Vec<PathBuf>, String> {
    Err("Буфер обмена с файлами доступен только в Windows.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{HotkeySettings, normalize_key, virtual_key};

    #[test]
    fn defaults_are_ctrl_off_and_alt_c_v_on() {
        let settings = HotkeySettings::default();
        assert!(!settings.intercept_ctrl);
        assert!(settings.custom_enabled);
        assert_eq!(settings.copy_key, "C");
        assert_eq!(settings.paste_key, "V");
    }

    #[test]
    fn custom_keys_accept_only_single_ascii_letters_or_digits() {
        assert_eq!(normalize_key("x").as_deref(), Some("X"));
        assert_eq!(normalize_key("7").as_deref(), Some("7"));
        assert!(normalize_key("Ctrl+C").is_none());
        assert!(normalize_key("é").is_none());
        assert!(normalize_key("AB").is_none());
        assert_eq!(virtual_key("C"), Some(0x43));
    }
}
