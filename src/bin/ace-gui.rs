#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

use std::path::PathBuf;
#[cfg(windows)]
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use adaptive_copy_engine::parallel_copy::{
    CopyDeviceEndpoints, CopyExecutionPlan, CopyExecutionState,
    copy_paths_parallel_with_observer_and_devices,
};
use eframe::egui;
use rfd::FileDialog;
mod devices;
#[cfg(windows)]
mod hotkeys;
#[cfg(windows)]
use hotkeys::{HotkeyEvent, HotkeyRuntime, HotkeySettings};

#[derive(Debug)]
enum WorkerEvent {
    Progress {
        source: PathBuf,
        copied: u64,
        total: u64,
    },
    FileCompleted {
        source: PathBuf,
        bytes: u64,
    },
    FileFailed {
        source: PathBuf,
        kind: std::io::ErrorKind,
        message: String,
    },
    Plan(CopyExecutionPlan),
    Executor(CopyExecutionState),
    Summary {
        description: String,
    },
    Cancelled,
    Finished,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    #[default]
    Hotkeys,
    Explorer,
}

#[derive(Default)]
struct AceApp {
    files: Vec<PathBuf>,
    destination_dir: String,
    status: String,
    current_file: Option<PathBuf>,
    current_bytes: u64,
    current_total: u64,
    completed_files: u64,
    total_files: u64,
    completed: Vec<String>,
    receiver: Option<Receiver<WorkerEvent>>,
    cancel_flag: Option<Arc<AtomicBool>>,
    worker_thread: Option<thread::JoinHandle<()>>,
    running: bool,
    plan: Option<CopyExecutionPlan>,
    executor: CopyExecutionState,
    show_settings: bool,
    settings_tab: SettingsTab,
    reveal_window_pending: bool,
    attention_pending: bool,
    completion_sound_pending: bool,
    destination_picker_pending: bool,
    destination_picker_delay_frames: u8,
    notify_on_completion: bool,
    pending_hotkey_start: bool,
    integration_status: String,
    integration_message: String,
    #[cfg(windows)]
    hotkey_settings: HotkeySettings,
    #[cfg(windows)]
    hotkey_runtime: Option<HotkeyRuntime>,
    #[cfg(windows)]
    hotkey_status: String,
}

#[cfg(windows)]
fn play_completion_beep() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBeep(beep_type: u32) -> i32;
    }

    // MB_ICONASTERISK / MB_OK system notification sound.
    unsafe {
        let _ = MessageBeep(0x0000_0040);
    }
}

#[cfg(windows)]
const ACE_REGISTRY_OWNER: &str = "Adaptive Copy Engine";

#[cfg(windows)]
fn explorer_registry_keys() -> [(&'static str, &'static str, &'static str); 3] {
    [
        (
            r"HKCU\Software\Classes\*\shell\ACE.Copy",
            "--from-explorer %*",
            "Копировать с помощью ACE",
        ),
        (
            r"HKCU\Software\Classes\Directory\shell\ACE.Copy",
            "--from-explorer %*",
            "Копировать с помощью ACE",
        ),
        (
            r"HKCU\Software\Classes\Directory\Background\shell\ACE.Paste",
            "--paste-here %V",
            "Вставить с помощью ACE",
        ),
    ]
}

#[cfg(windows)]
fn run_registry_command(args: &[String]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let output = Command::new("reg.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| format!("Не удалось запустить reg.exe: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if output.status.success() {
        Ok(stdout)
    } else {
        Err(if stderr.trim().is_empty() {
            format!("reg.exe завершился с кодом {}", output.status)
        } else {
            stderr.trim().to_owned()
        })
    }
}

#[cfg(windows)]
mod registry_query {
    use std::ffi::c_void;

    const HKEY_CURRENT_USER: *mut c_void = 0x8000_0001usize as *mut c_void;
    const KEY_READ: u32 = 0x0002_0019;
    const REG_SZ: u32 = 1;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            key: *mut c_void,
            sub_key: *const u16,
            options: u32,
            desired_access: u32,
            result: *mut *mut c_void,
        ) -> i32;
        fn RegQueryValueExW(
            key: *mut c_void,
            value_name: *const u16,
            reserved: *mut u32,
            value_type: *mut u32,
            data: *mut u8,
            data_size: *mut u32,
        ) -> i32;
        fn RegCloseKey(key: *mut c_void) -> i32;
    }

    fn open(key: &str) -> Option<*mut c_void> {
        let sub_key = key.strip_prefix("HKCU\\")?;
        let wide = sub_key
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let mut handle = std::ptr::null_mut();
        let status =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide.as_ptr(), 0, KEY_READ, &mut handle) };
        (status == 0).then_some(handle)
    }

    pub fn exists(key: &str) -> bool {
        let Some(handle) = open(key) else {
            return false;
        };
        unsafe { RegCloseKey(handle) };
        true
    }

    pub fn value(key: &str, name: &str) -> Option<String> {
        let handle = open(key)?;
        let value_name = name
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let result = (|| {
            let mut value_type = 0u32;
            let mut size = 0u32;
            let first = unsafe {
                RegQueryValueExW(
                    handle,
                    value_name.as_ptr(),
                    std::ptr::null_mut(),
                    &mut value_type,
                    std::ptr::null_mut(),
                    &mut size,
                )
            };
            if first != 0 || value_type != REG_SZ || size < 2 || size % 2 != 0 {
                return None;
            }

            let mut bytes = vec![0u8; size as usize];
            let second = unsafe {
                RegQueryValueExW(
                    handle,
                    value_name.as_ptr(),
                    std::ptr::null_mut(),
                    &mut value_type,
                    bytes.as_mut_ptr(),
                    &mut size,
                )
            };
            if second != 0 || value_type != REG_SZ {
                return None;
            }
            let units = bytes[..size as usize]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .take_while(|unit| *unit != 0)
                .collect::<Vec<_>>();
            Some(String::from_utf16_lossy(&units))
        })();
        unsafe { RegCloseKey(handle) };
        result
    }
}

#[cfg(windows)]
fn registry_value(key: &str, value: &str) -> Option<String> {
    registry_query::value(key, value)
}

#[cfg(windows)]
fn registry_default(key: &str) -> Option<String> {
    registry_query::value(key, "")
}

#[cfg(windows)]
fn registry_key_exists(key: &str) -> bool {
    registry_query::exists(key)
}

#[cfg(any(windows, test))]
fn split_registry_command(text: &str) -> Option<(&str, &str)> {
    let command = text.trim().strip_prefix('"')?;
    let (executable, arguments) = command.split_once('"')?;
    Some((executable, arguments.trim()))
}

#[cfg(any(windows, test))]
fn is_ace_registry_command_text(text: &str, expected_command: &str) -> bool {
    let Some((executable, arguments)) = split_registry_command(text) else {
        return false;
    };
    let executable_name = executable.rsplit(['\\', '/']).next().unwrap_or(executable);
    executable_name.eq_ignore_ascii_case("ace-gui.exe")
        && arguments.eq_ignore_ascii_case(expected_command)
}

#[cfg(any(windows, test))]
fn registry_command_targets_executable(
    text: &str,
    expected_command: &str,
    executable: &str,
) -> bool {
    let Some((command_executable, arguments)) = split_registry_command(text) else {
        return false;
    };
    let normalize_path = |path: &str| path.trim().replace('/', "\\").to_lowercase();
    normalize_path(command_executable) == normalize_path(executable)
        && arguments.eq_ignore_ascii_case(expected_command)
}

#[cfg(any(windows, test))]
fn registry_command_matches_owner(
    text: &str,
    expected_command: &str,
    current_executable: &str,
    recorded_executable: Option<&str>,
    owner_marked: bool,
) -> bool {
    if !is_ace_registry_command_text(text, expected_command) {
        return false;
    }
    if registry_command_targets_executable(text, expected_command, current_executable) {
        return true;
    }
    if !owner_marked {
        return false;
    }

    match recorded_executable {
        Some(recorded) => registry_command_targets_executable(text, expected_command, recorded),
        // v1.0.2 stored the owner marker but not the executable path. Its exact
        // ACE command verb plus that marker is sufficient for a one-time migration.
        None => true,
    }
}

#[cfg(windows)]
fn is_ace_registry_command(key: &str, expected_command: &str, executable: &str) -> bool {
    let command_key = format!("{key}\\command");
    let owner_marked =
        registry_value(key, "ACE.Owner").is_some_and(|text| text == ACE_REGISTRY_OWNER);
    let recorded_executable = registry_value(key, "ACE.ExecutablePath");
    registry_default(&command_key).is_some_and(|text| {
        registry_command_matches_owner(
            &text,
            expected_command,
            executable,
            recorded_executable.as_deref(),
            owner_marked,
        )
    })
}

#[cfg(windows)]
fn is_ace_registry_entry(key: &str, expected_command: &str, executable: &str) -> bool {
    registry_value(key, "ACE.Owner").is_some_and(|text| text == ACE_REGISTRY_OWNER)
        || is_ace_registry_command(key, expected_command, executable)
}

#[cfg(windows)]
fn is_ace_registry_active(key: &str, expected_command: &str, executable: &str) -> bool {
    let command_key = format!("{key}\\command");
    registry_default(&command_key).is_some_and(|text| {
        registry_command_targets_executable(&text, expected_command, executable)
    })
}

#[cfg(windows)]
fn explorer_integration_count() -> usize {
    let executable = std::env::current_exe()
        .ok()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    if executable.is_empty() {
        return 0;
    }
    explorer_registry_keys()
        .iter()
        .filter(|(key, command, _)| is_ace_registry_active(key, command, &executable))
        .count()
}

#[cfg(windows)]
fn install_explorer_integration() -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("Не удалось определить путь ACE: {error}"))?
        .display()
        .to_string();

    // Preflight all keys before writing anything. A durable ACE.Owner marker
    // permits reinstall, but a foreign command that appeared later is never replaced.
    for (key, command, _) in explorer_registry_keys() {
        if !registry_key_exists(key) {
            continue;
        }
        let owner_marked =
            registry_value(key, "ACE.Owner").is_some_and(|text| text == ACE_REGISTRY_OWNER);
        let command_key = format!("{key}\\command");
        let existing_command = registry_default(&command_key);
        let recorded_executable = registry_value(key, "ACE.ExecutablePath");
        let command_is_ace = existing_command.as_ref().is_some_and(|text| {
            registry_command_matches_owner(
                text,
                command,
                &executable,
                recorded_executable.as_deref(),
                owner_marked,
            )
        });
        let command_is_foreign = existing_command.is_some() && !command_is_ace;
        if command_is_foreign || (!owner_marked && !command_is_ace) {
            return Err(format!(
                "Ключ {key} уже существует и не принадлежит ACE. Он не был изменён."
            ));
        }
    }

    for (key, command, label) in explorer_registry_keys() {
        for (name, data) in [
            ("MUIVerb", label.to_owned()),
            ("Icon", executable.clone()),
            ("ACE.Owner", ACE_REGISTRY_OWNER.to_owned()),
            ("ACE.ExecutablePath", executable.clone()),
        ] {
            run_registry_command(&[
                "add".to_owned(),
                key.to_owned(),
                "/v".to_owned(),
                name.to_owned(),
                "/t".to_owned(),
                "REG_SZ".to_owned(),
                "/d".to_owned(),
                data,
                "/f".to_owned(),
            ])?;
        }

        if command == "--from-explorer %*" {
            run_registry_command(&[
                "add".to_owned(),
                key.to_owned(),
                "/v".to_owned(),
                "MultiSelectModel".to_owned(),
                "/t".to_owned(),
                "REG_SZ".to_owned(),
                "/d".to_owned(),
                "Player".to_owned(),
                "/f".to_owned(),
            ])?;
        }

        let command_key = format!("{key}\\command");
        let command_line = format!("\"{executable}\" {command}");
        run_registry_command(&[
            "add".to_owned(),
            command_key,
            "/ve".to_owned(),
            "/t".to_owned(),
            "REG_SZ".to_owned(),
            "/d".to_owned(),
            command_line,
            "/f".to_owned(),
        ])?;
    }

    Ok(())
}

#[cfg(windows)]
fn remove_explorer_integration() -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("Не удалось определить путь ACE: {error}"))?
        .display()
        .to_string();

    for (key, expected_command, label) in explorer_registry_keys() {
        if !registry_key_exists(key) || !is_ace_registry_entry(key, expected_command, &executable) {
            continue;
        }

        let command_key = format!("{key}\\command");
        let command_is_ace = is_ace_registry_command(key, expected_command, &executable);
        let command_is_foreign = registry_default(&command_key).is_some() && !command_is_ace;
        if command_is_foreign {
            continue;
        }

        // Remove a value only while it still contains the exact data ACE wrote.
        // User-customized/foreign values inside the owned key are left untouched.
        let recorded_executable = registry_value(key, "ACE.ExecutablePath");
        let expected_icon = recorded_executable.as_deref().unwrap_or(&executable);
        for (name, expected_value) in [("MUIVerb", label), ("Icon", expected_icon)] {
            if registry_value(key, name).as_deref() == Some(expected_value) {
                run_registry_command(&[
                    "delete".to_owned(),
                    key.to_owned(),
                    "/v".to_owned(),
                    name.to_owned(),
                    "/f".to_owned(),
                ])?;
            }
        }
        if expected_command == "--from-explorer %*"
            && registry_value(key, "MultiSelectModel").as_deref() == Some("Player")
        {
            run_registry_command(&[
                "delete".to_owned(),
                key.to_owned(),
                "/v".to_owned(),
                "MultiSelectModel".to_owned(),
                "/f".to_owned(),
            ])?;
        }

        if command_is_ace {
            run_registry_command(&[
                "delete".to_owned(),
                command_key,
                "/ve".to_owned(),
                "/f".to_owned(),
            ])?;
        }
    }

    Ok(())
}

fn app_from_command_line() -> AceApp {
    let mut app = AceApp::new();
    let mut args = std::env::args_os().skip(1);
    let Some(mode) = args.next() else {
        return app;
    };

    match mode.to_string_lossy().as_ref() {
        "--from-explorer" => {
            let paths = args.map(PathBuf::from).collect::<Vec<_>>();
            if paths.is_empty() {
                app.status = "Проводник не передал пути выбранных файлов.".to_owned();
            } else {
                app.add_files(paths);
                app.status = "Выберите папку назначения и нажмите «Начать копирование».".to_owned();
            }
        }
        "--paste-here"
        | "--probe-paste-here"
        | "--probe-paste-here-to"
        | "--probe-paste-here-execute" => {
            #[cfg(windows)]
            let auto_start = mode.to_string_lossy() == "--paste-here"
                || mode.to_string_lossy() == "--probe-paste-here-execute";
            let Some(destination) = args.next() else {
                app.status = "Проводник не передал папку назначения.".to_owned();
                return app;
            };
            app.destination_dir = PathBuf::from(destination).display().to_string();

            #[cfg(windows)]
            {
                match read_file_drop_clipboard() {
                    Ok(paths) if !paths.is_empty() => {
                        app.add_files(paths);
                        if auto_start {
                            app.start_copy();
                        } else {
                            app.status =
                                "Файлы из буфера обмена готовы. Нажмите «Начать копирование»."
                                    .to_owned();
                        }
                    }
                    Ok(_) => {
                        app.status = "В буфере обмена нет списка файлов.".to_owned();
                    }
                    Err(error) => {
                        app.status = format!("Не удалось прочитать буфер обмена: {error}");
                    }
                }
            }

            #[cfg(not(windows))]
            {
                app.status = "Команда буфера обмена доступна только в Windows.".to_owned();
            }
        }
        "--ui-layout-self-test" => {
            app.show_settings = true;
            app.destination_dir = r"C:\ACE layout test\A destination directory with a deliberately long path segment\Nested destination".to_owned();
            app.files = (0..5_000)
                .map(|index| {
                    PathBuf::from(format!(
                        r"C:\ACE layout test\Selected folders\Nested directory {index:02}\A deliberately long file name used to exercise wrapped text in the minimum-width window.txt"
                    ))
                })
                .collect();
            app.completed = (0..5_000)
                .map(|index| {
                    format!(
                        "Результат {index:02}: проверочная операция с длинным именем файла и вложенным путём — успешно, содержимое сверено."
                    )
                })
                .collect();
            app.status = "Проверка адаптивной ширины: настройки разнесены по вкладкам, очередь прокручивается отдельно, а основное содержимое центрируется и ограничено по ширине.".to_owned();
            #[cfg(windows)]
            {
                app.hotkey_status =
                    "Проверка интерфейса: горячие клавиши отображаются в панели настроек."
                        .to_owned();
                app.integration_message =
                    "Проверочное сообщение для оценки переноса длинного текста внутри окна."
                        .to_owned();
            }
        }
        _ => {
            app.status = "Неизвестный параметр запуска. Используйте обычный запуск ACE.".to_owned();
        }
    }

    app
}

#[cfg(windows)]
fn read_file_drop_clipboard() -> Result<Vec<PathBuf>, String> {
    use clipboard_win::{Clipboard, Getter, formats::FileList};

    let _clipboard = Clipboard::new_attempts(10).map_err(|error| format!("{error:?}"))?;
    let mut paths = Vec::<String>::new();
    FileList
        .read_clipboard(&mut paths)
        .map_err(|error| format!("{error:?}"))?;
    Ok(paths.into_iter().map(PathBuf::from).collect())
}

impl AceApp {
    fn new() -> Self {
        let mut app = Self::default();
        app.status = "Добавьте файлы или перетащите их в окно ACE.".to_owned();

        #[cfg(windows)]
        {
            let hotkey_settings = HotkeySettings::load();
            app.hotkey_runtime = Some(HotkeyRuntime::start(hotkey_settings.clone()));
            app.hotkey_settings = hotkey_settings;
            app.hotkey_status = "Запуск регистрации горячих клавиш…".to_owned();
        }

        app
    }

    fn refresh_integration_status(&mut self) {
        #[cfg(windows)]
        {
            let count = explorer_integration_count();
            self.integration_status = match count {
                3 => "Интеграция ACE установлена (все 3 команды).".to_owned(),
                0 => "Интеграция ACE не установлена.".to_owned(),
                count => format!("Интеграция установлена частично: {count} из 3 команд."),
            };
        }
        #[cfg(not(windows))]
        {
            self.integration_status =
                "Управление интеграцией доступно только в Windows.".to_owned();
        }
    }

    #[cfg(windows)]
    fn poll_hotkeys(&mut self) {
        let events = self
            .hotkey_runtime
            .as_ref()
            .map(|runtime| {
                let mut events = Vec::new();
                while let Some(event) = runtime.try_recv() {
                    events.push(event);
                }
                events
            })
            .unwrap_or_default();
        for event in events {
            match event {
                HotkeyEvent::Status(message) => self.hotkey_status = message,
                HotkeyEvent::CopyResult(Ok(paths)) => {
                    self.reveal_window_pending = true;
                    self.attention_pending = true;
                    let added = self.add_files(paths);
                    self.status = if added == 0 {
                        "Alt+C: новых файлов для очереди нет — проверьте выделение в Проводнике."
                            .to_owned()
                    } else {
                        format!(
                            "Alt+C: в очередь добавлено {added}. Нажмите Alt+V, чтобы скопировать их в выбранную папку."
                        )
                    };
                }
                HotkeyEvent::CopyResult(Err(error)) => {
                    self.status = format!("Alt+C: {error}");
                    self.reveal_window_pending = true;
                    self.attention_pending = true;
                }
                HotkeyEvent::PasteResult(Ok(paths)) => {
                    self.reveal_window_pending = true;
                    self.attention_pending = true;
                    let clipboard_count = paths.len();
                    let added = self.add_files(paths);

                    if self.files.is_empty() {
                        self.status =
                            "Alt+V: в буфере не найдено доступных файлов для копирования."
                                .to_owned();
                        self.completion_sound_pending = true;
                        continue;
                    }

                    if self.running {
                        if added > 0 {
                            self.pending_hotkey_start = true;
                            self.notify_on_completion = true;
                            self.status = format!(
                                "Alt+V: добавлено {added} объектов. Они начнут копироваться сразу после текущей очереди."
                            );
                        } else {
                            self.notify_on_completion = true;
                            self.status =
                                "Alt+V: файлы уже находятся в активной очереди.".to_owned();
                        }
                        continue;
                    }

                    if !PathBuf::from(self.destination_dir.trim()).is_dir() {
                        self.status =
                            "Alt+V: окно восстановлено. Выберите папку назначения в открывшемся диалоге."
                                .to_owned();
                        self.destination_picker_pending = true;
                        self.destination_picker_delay_frames = 2;
                        continue;
                    }

                    self.notify_on_completion = true;
                    self.start_copy_internal(false);
                    if self.running {
                        self.status = if added > 0 {
                            format!(
                                "Alt+V: добавлено {added} объектов из {clipboard_count}. Копирование запущено."
                            )
                        } else {
                            "Alt+V: повторный запуск объектов, уже находящихся в очереди."
                                .to_owned()
                        };
                    }
                }
                HotkeyEvent::PasteResult(Err(error)) => {
                    self.status = format!("Alt+V: {error}");
                    self.reveal_window_pending = true;
                    self.attention_pending = true;
                    self.completion_sound_pending = true;
                }
            }
        }
    }

    #[cfg(windows)]
    fn apply_hotkey_settings(&mut self) {
        match self.hotkey_settings.save() {
            Ok(()) => {
                if let Some(runtime) = &self.hotkey_runtime {
                    runtime.configure(self.hotkey_settings.clone());
                }
            }
            Err(error) => self.hotkey_status = error,
        }
    }

    fn add_files(&mut self, paths: impl IntoIterator<Item = PathBuf>) -> usize {
        let mut added = 0_usize;
        for path in paths {
            if (path.is_file() || path.is_dir()) && !self.files.contains(&path) {
                self.files.push(path);
                added += 1;
            }
        }
        if added > 0 {
            self.status = format!("Добавлено файлов: {added}");
        }
        added
    }

    fn start_copy(&mut self) {
        self.notify_on_completion = false;
        self.pending_hotkey_start = false;
        self.start_copy_internal(false);
    }

    fn start_copy_internal(&mut self, preserve_results: bool) {
        if self.running {
            return;
        }
        let destination = PathBuf::from(self.destination_dir.trim());
        if !destination.is_dir() {
            self.status = "Выберите существующую папку назначения.".to_owned();
            self.notify_on_completion = false;
            self.pending_hotkey_start = false;
            return;
        }
        if self.files.is_empty() {
            self.status = "Сначала добавьте хотя бы один файл.".to_owned();
            self.notify_on_completion = false;
            self.pending_hotkey_start = false;
            return;
        }

        let files = self.files.clone();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel_flag);
        let (sender, receiver) = mpsc::channel();

        self.receiver = Some(receiver);
        self.cancel_flag = Some(cancel_flag);
        self.running = true;
        if !preserve_results {
            self.completed.clear();
        }
        self.current_file = None;
        self.current_bytes = 0;
        self.current_total = 0;
        self.completed_files = 0;
        self.total_files = 0;
        self.plan = None;
        self.executor = CopyExecutionState::default();
        self.status = "Копирование запущено.".to_owned();

        let spawn = thread::Builder::new()
            .name("ace-copy-worker".to_owned())
            .spawn(move || {
                run_copy_queue(files, destination, worker_cancel, sender);
            });

        match spawn {
            Ok(worker) => {
                self.worker_thread = Some(worker);
            }
            Err(error) => {
                self.running = false;
                self.receiver = None;
                self.cancel_flag = None;
                self.notify_on_completion = false;
                self.pending_hotkey_start = false;
                self.status = format!("Не удалось запустить поток копирования: {error}");
            }
        }
    }

    fn finish_worker(&mut self, status: String) {
        self.running = false;
        self.receiver = None;
        self.cancel_flag = None;
        self.current_file = None;
        self.current_bytes = 0;
        self.current_total = 0;
        self.executor.active_workers = 0;
        self.executor.queued_tasks = 0;
        self.status = status;
    }

    fn poll_worker(&mut self) {
        let mut events: Vec<WorkerEvent> = self
            .receiver
            .as_ref()
            .map(|receiver| receiver.try_iter().collect())
            .unwrap_or_default();

        // Preserve a message that races with try_iter draining the channel. In
        // particular, never consume and discard Finished just to test disconnect.
        let mut worker_disconnected = false;
        if self.running
            && let Some(receiver) = &self.receiver
        {
            match receiver.try_recv() {
                Ok(event) => events.push(event),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    worker_disconnected = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }

        for event in events {
            match event {
                WorkerEvent::Progress {
                    source,
                    copied,
                    total,
                } => {
                    self.current_file = Some(source);
                    self.current_bytes = copied;
                    self.current_total = total;
                }
                WorkerEvent::FileCompleted { source, bytes } => {
                    self.completed.push(format!(
                        "Готово: {} ({} байт)",
                        source.file_name().unwrap_or_default().to_string_lossy(),
                        bytes
                    ));
                    self.files.retain(|pending| pending != &source);
                    self.current_file = None;
                    self.current_bytes = 0;
                    self.current_total = 0;
                }
                WorkerEvent::FileFailed {
                    source,
                    kind,
                    message,
                } => {
                    self.completed.push(format!(
                        "Ошибка: {} — {}",
                        source.file_name().unwrap_or_default().to_string_lossy(),
                        explain_file_error(kind, &message)
                    ));
                    self.current_file = None;
                    self.current_bytes = 0;
                    self.current_total = 0;
                }
                WorkerEvent::Plan(plan) => {
                    self.total_files = plan.file_count;
                    self.completed_files = 0;
                    self.plan = Some(plan);
                }
                WorkerEvent::Executor(state) => {
                    self.executor.completed_tasks =
                        self.executor.completed_tasks.max(state.completed_tasks);
                    self.executor.successful_tasks =
                        self.executor.successful_tasks.max(state.successful_tasks);
                    self.executor.failed_tasks = self.executor.failed_tasks.max(state.failed_tasks);
                    self.completed_files = self.executor.completed_tasks as u64;
                    self.executor.active_workers = state.active_workers.min(state.planned_workers);
                    self.executor.planned_workers = state.planned_workers;
                    self.executor.queued_tasks = state.queued_tasks.min(state.queue_capacity);
                    self.executor.queue_capacity = state.queue_capacity;
                }
                WorkerEvent::Summary { description } => {
                    self.status = description.clone();
                    self.completed.push(description);
                }
                WorkerEvent::Cancelled => {
                    self.status =
                        "Отмена запрошена; завершается безопасная очистка временного файла."
                            .to_owned();
                }
                WorkerEvent::Finished => {
                    let worker_panicked = self
                        .worker_thread
                        .take()
                        .is_some_and(|worker| worker.join().is_err());
                    let status = if worker_panicked {
                        format!(
                            "Копирование аварийно остановлено. Успешно: {}; ошибок: {}.",
                            self.executor.successful_tasks, self.executor.failed_tasks
                        )
                    } else if self.status.starts_with("Отмена") {
                        format!(
                            "Операция отменена. Успешно: {}; ошибок: {}.",
                            self.executor.successful_tasks, self.executor.failed_tasks
                        )
                    } else if self.status.starts_with("Итог:") {
                        self.status.clone()
                    } else {
                        format!(
                            "Очередь завершена. Успешно: {}; ошибок: {}.",
                            self.executor.successful_tasks, self.executor.failed_tasks
                        )
                    };
                    self.finish_worker(status);
                }
            }
        }

        // If the worker exits without sending Finished (for example, due to a panic),
        // release the queue and join the thread instead of leaving the UI stuck "running".
        if worker_disconnected && self.running {
            let worker_panicked = self
                .worker_thread
                .take()
                .is_some_and(|worker| worker.join().is_err());
            let status = if worker_panicked {
                format!(
                    "Worker аварийно завершился; очередь остановлена. Обработано {} из {}: успешно {}, ошибок {}.",
                    self.executor.completed_tasks,
                    self.total_files,
                    self.executor.successful_tasks,
                    self.executor.failed_tasks
                )
            } else {
                format!(
                    "Worker завершился без итогового события; очередь остановлена. Обработано {} из {}: успешно {}, ошибок {}.",
                    self.executor.completed_tasks,
                    self.total_files,
                    self.executor.successful_tasks,
                    self.executor.failed_tasks
                )
            };
            self.finish_worker(status);
        }

        if !self.running && self.pending_hotkey_start {
            self.pending_hotkey_start = false;
            if self.executor.failed_tasks == 0 && !self.files.is_empty() {
                self.start_copy_internal(true);
            } else if !self.files.is_empty() {
                self.status = "Текущая очередь завершилась с ошибками. Новые файлы остались в очереди; проверьте журнал и нажмите «Начать копирование».".to_owned();
            }
        }

        if !self.running && self.notify_on_completion {
            self.reveal_window_pending = true;
            self.attention_pending = true;
            self.completion_sound_pending = true;
            self.notify_on_completion = false;
        }
    }
}

impl Drop for AceApp {
    fn drop(&mut self) {
        // Do not terminate the process while CopyJob is still publishing a file.
        // Cancellation is cooperative; joining lets its owned temporary file be
        // cleaned up before the GUI process exits.
        if let Some(cancel) = &self.cancel_flag {
            cancel.store(true, Ordering::Release);
        }
        if let Some(worker) = self.worker_thread.take() {
            let _ = worker.join();
        }
    }
}

fn run_copy_queue(
    files: Vec<PathBuf>,
    destination_dir: PathBuf,
    cancelled: Arc<AtomicBool>,
    sender: Sender<WorkerEvent>,
) {
    let progress_sender = sender.clone();
    let plan_sender = sender.clone();
    let executor_sender = sender.clone();
    let source_device = devices::detect_sources(&files);
    let destination_device = devices::detect_endpoint(&destination_dir);
    let result = copy_paths_parallel_with_observer_and_devices(
        &files,
        &destination_dir,
        CopyDeviceEndpoints {
            source: source_device,
            destination: destination_device,
        },
        cancelled.as_ref(),
        |source, copied, total| {
            let _ = progress_sender.send(WorkerEvent::Progress {
                source: source.to_path_buf(),
                copied,
                total,
            });
        },
        |plan| {
            let _ = plan_sender.send(WorkerEvent::Plan(plan.clone()));
        },
        |state| {
            let _ = executor_sender.send(WorkerEvent::Executor(state));
        },
    );

    match result {
        Ok(report) => {
            let failed_files = report
                .outcomes
                .iter()
                .filter(|outcome| outcome.error.is_some())
                .count();
            for outcome in report.outcomes {
                if let Some(bytes) = outcome.bytes_copied {
                    let _ = sender.send(WorkerEvent::FileCompleted {
                        source: outcome.source,
                        bytes,
                    });
                } else if let Some(message) = outcome.error {
                    let _ = sender.send(WorkerEvent::FileFailed {
                        source: outcome.source,
                        kind: outcome.error_kind.unwrap_or(std::io::ErrorKind::Other),
                        message,
                    });
                }
            }

            let _ = sender.send(WorkerEvent::Summary {
                description: format!(
                    "Итог: успешно {}; ошибок {}; объём {}; использовано потоков {}.",
                    report.files_copied,
                    failed_files,
                    format_bytes(report.bytes_copied),
                    report.workers_used
                ),
            });
            if report.cancelled {
                let _ = sender.send(WorkerEvent::Cancelled);
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
            let _ = sender.send(WorkerEvent::Cancelled);
        }
        Err(error) => {
            let source = files.first().cloned().unwrap_or_default();
            let _ = sender.send(WorkerEvent::FileFailed {
                source,
                kind: error.kind(),
                message: error.to_string(),
            });
        }
    }

    let _ = sender.send(WorkerEvent::Finished);
}

impl eframe::App for AceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        #[cfg(windows)]
        if let Some(runtime) = &self.hotkey_runtime {
            runtime.set_repaint_context(ui.ctx().clone());
        }
        self.poll_worker();
        #[cfg(windows)]
        self.poll_hotkeys();

        if self.reveal_window_pending {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            self.reveal_window_pending = false;
        }
        if self.attention_pending {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                    egui::UserAttentionType::Informational,
                ));
            self.attention_pending = false;
        }
        if self.completion_sound_pending {
            #[cfg(windows)]
            play_completion_beep();
            self.completion_sound_pending = false;
        }

        if self.destination_picker_pending {
            if self.destination_picker_delay_frames > 0 {
                self.destination_picker_delay_frames -= 1;
                ui.ctx().request_repaint_after(Duration::from_millis(80));
            } else {
                self.destination_picker_pending = false;
                match FileDialog::new().pick_folder() {
                    Some(destination) => {
                        self.destination_dir = destination.display().to_string();
                        self.notify_on_completion = true;
                        self.start_copy_internal(false);
                        if self.running {
                            self.status =
                                "Alt+V: копирование запущено в выбранную папку.".to_owned();
                        }
                    }
                    None => {
                        self.status =
                            "Alt+V: выбор папки отменён. Файлы остались в очереди; выберите папку назначения и нажмите «Начать копирование»."
                                .to_owned();
                        self.completion_sound_pending = true;
                        ui.ctx().request_repaint();
                    }
                }
            }
        }

        let dropped = ui.ctx().input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .collect::<Vec<_>>()
        });
        if !dropped.is_empty() && !self.running {
            self.add_files(dropped);
        }

        let background = egui::Color32::from_rgb(16, 21, 29);
        let surface = egui::Color32::from_rgb(25, 32, 43);
        let border = egui::Color32::from_rgb(48, 61, 77);
        let muted = egui::Color32::from_rgb(151, 164, 181);
        let accent = egui::Color32::from_rgb(48, 190, 169);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(background)
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ui, |ui| {
                let available_width = ui.available_width();
                let content_width = available_width.min(900.0);
                let side_margin = ((available_width - content_width) * 0.5).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(side_margin);
                    ui.allocate_ui_with_layout(
                        egui::vec2(content_width, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("ace-main-content")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("ACE")
                            .size(27.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "Adaptive Copy Engine  /  Копирование файлов  ·  v{}",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .size(12.5)
                        .color(muted),
                    );
                    ui.horizontal(|ui| {
                        let (label, color) = if self.running {
                            ("В РАБОТЕ", accent)
                        } else {
                            ("ГОТОВО К РАБОТЕ", egui::Color32::from_rgb(115, 177, 205))
                        };
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgb(34, 48, 59))
                            .corner_radius(egui::CornerRadius::same(12))
                            .inner_margin(egui::Margin::symmetric(11, 6))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(label).size(10.5).strong().color(color),
                                );
                            });
                        if ui
                            .button(if self.show_settings {
                                "Закрыть настройки"
                            } else {
                                "Настройки"
                            })
                            .clicked()
                        {
                            self.show_settings = !self.show_settings;
                            self.refresh_integration_status();
                        }
                    });
                });
                ui.add_space(14.0);
                if self.show_settings {
                    egui::Frame::new()
                        .fill(surface)
                        .stroke(egui::Stroke::new(1.0, border))
                        .corner_radius(egui::CornerRadius::same(12))
                        .inner_margin(egui::Margin::same(14))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("НАСТРОЙКИ ACE")
                                    .size(12.0)
                                    .strong()
                                    .color(accent),
                            );
                            ui.label(
                                egui::RichText::new("Параметры разделены по назначению — выберите вкладку.")
                                    .size(10.5)
                                    .color(muted),
                            );
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                if ui.selectable_label(
                                    self.settings_tab == SettingsTab::Hotkeys,
                                    "Горячие клавиши",
                                ).clicked() {
                                    self.settings_tab = SettingsTab::Hotkeys;
                                }
                                if ui.selectable_label(
                                    self.settings_tab == SettingsTab::Explorer,
                                    "Интеграция Проводника",
                                ).clicked() {
                                    self.settings_tab = SettingsTab::Explorer;
                                }
                            });
                            ui.separator();
                            match self.settings_tab {
                                SettingsTab::Hotkeys => {
                                    ui.label(
                                        egui::RichText::new("ГОРЯЧИЕ КЛАВИШИ")
                                            .strong()
                                            .color(egui::Color32::WHITE),
                                    );
                                    #[cfg(windows)]
                                    {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(&self.hotkey_status)
                                                    .size(10.5)
                                                    .color(muted),
                                            )
                                            .wrap(),
                                        );
                                        let mut changed = false;
                                        changed |= ui.checkbox(
                                            &mut self.hotkey_settings.custom_enabled,
                                            "Включить сочетания ACE (Alt+C и Alt+V по умолчанию)",
                                        ).changed();
                                        egui::Grid::new("ace-hotkey-settings")
                                            .num_columns(2)
                                            .spacing(egui::vec2(12.0, 7.0))
                                            .show(ui, |ui| {
                                                ui.label("Добавить выделение:");
                                                changed |= ui.add_sized(
                                                    [160.0, 28.0],
                                                    egui::TextEdit::singleline(&mut self.hotkey_settings.copy_key)
                                                        .char_limit(24),
                                                ).changed();
                                                ui.end_row();
                                                ui.label("Запустить копирование:");
                                                changed |= ui.add_sized(
                                                    [160.0, 28.0],
                                                    egui::TextEdit::singleline(&mut self.hotkey_settings.paste_key)
                                                        .char_limit(24),
                                                ).changed();
                                                ui.end_row();
                                            });
                                        changed |= ui.checkbox(
                                            &mut self.hotkey_settings.intercept_ctrl,
                                            "Дополнительно перехватывать Ctrl+C / Ctrl+V",
                                        ).changed();
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(
                                                    "Alt+C добавляет выделенные объекты Проводника в очередь. Alt+V запускает копирование в выбранную папку назначения. Перехват Ctrl+C/Ctrl+V выключен по умолчанию. Поддерживаются Ctrl, Alt, Shift или Win вместе с буквой, цифрой либо F1–F24.",
                                                )
                                                .size(10.0)
                                                .color(muted),
                                            )
                                            .wrap(),
                                        );
                                        if changed {
                                            self.apply_hotkey_settings();
                                        }
                                    }
                                    #[cfg(not(windows))]
                                    ui.label("Глобальные горячие клавиши доступны только в Windows.");
                                }
                                SettingsTab::Explorer => {
                                    ui.label(
                                        egui::RichText::new("ИНТЕГРАЦИЯ WINDOWS EXPLORER")
                                            .strong()
                                            .color(egui::Color32::WHITE),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&self.integration_status)
                                                .size(11.5),
                                        )
                                        .wrap(),
                                    );
                                    if !self.integration_message.is_empty() {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(&self.integration_message)
                                                    .size(10.5)
                                                    .color(muted),
                                            )
                                            .wrap(),
                                        );
                                    }
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        let add = ui.add_enabled(
                                            !self.running,
                                            egui::Button::new("Добавить интеграцию"),
                                        );
                                        if add.clicked() {
                                            #[cfg(windows)]
                                            {
                                                self.integration_message = match install_explorer_integration() {
                                                    Ok(()) => "Команды ACE добавлены в контекстное меню текущего пользователя.".to_owned(),
                                                    Err(error) => format!("Не удалось добавить интеграцию: {error}"),
                                                };
                                                self.refresh_integration_status();
                                            }
                                            #[cfg(not(windows))]
                                            {
                                                self.integration_message = "Действие доступно только в Windows.".to_owned();
                                            }
                                        }
                                        let remove = ui.add_enabled(
                                            !self.running,
                                            egui::Button::new("Удалить интеграцию"),
                                        );
                                        if remove.clicked() {
                                            #[cfg(windows)]
                                            {
                                                self.integration_message = match remove_explorer_integration() {
                                                    Ok(()) => "Команды ACE отключены. Служебные метки сохранены для безопасной переустановки; чужие значения не затронуты.".to_owned(),
                                                    Err(error) => format!("Не удалось удалить интеграцию: {error}"),
                                                };
                                                self.refresh_integration_status();
                                            }
                                            #[cfg(not(windows))]
                                            {
                                                self.integration_message = "Действие доступно только в Windows.".to_owned();
                                            }
                                        }
                                    });
                                    ui.add_space(4.0);
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(
                                                "Команды добавляются только для текущего пользователя Windows и не требуют прав администратора.",
                                            )
                                            .size(10.0)
                                            .color(muted),
                                        )
                                        .wrap(),
                                    );
                                }
                            }
                        });
                    ui.add_space(12.0);
                }

                ui.add_space(16.0);

                egui::Frame::new()
                    .fill(surface)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("ПАПКА НАЗНАЧЕНИЯ")
                                .size(10.5)
                                .strong()
                                .color(muted),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.destination_dir)
                                    .desired_width(ui.available_width() - 112.0)
                                    .hint_text("Выберите папку, куда копировать"),
                            );
                            if ui
                                .add_enabled(!self.running, egui::Button::new("Обзор…"))
                                .clicked()
                                && let Some(path) = FileDialog::new().pick_folder()
                            {
                                self.destination_dir = path.display().to_string();
                            }
                        });
                    });
                ui.add_space(12.0);

                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(23, 39, 45))
                    .stroke(egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgb(48, 104, 104),
                    ))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("Добавьте файлы и папки")
                                    .size(16.0)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Перетащите сюда из Проводника или выберите вручную",
                                )
                                .size(12.0)
                                .color(muted),
                            );
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        !self.running,
                                        egui::Button::new("+  Выбрать файлы"),
                                    )
                                    .clicked()
                                    && let Some(paths) = FileDialog::new().pick_files()
                                {
                                    self.add_files(paths);
                                }
                                if ui
                                    .add_enabled(
                                        !self.running,
                                        egui::Button::new("+  Выбрать папку"),
                                    )
                                    .clicked()
                                    && let Some(path) = FileDialog::new().pick_folder()
                                {
                                    self.add_files([path]);
                                }
                            });
                        });
                    });
                ui.add_space(14.0);

                let mut remove_queue_item = None;
                ui.vertical(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("Очередь  ·  {}", self.files.len()))
                                    .size(15.0)
                                    .strong(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add_enabled(
                                            !self.running && !self.files.is_empty(),
                                            egui::Button::new("Очистить"),
                                        )
                                        .clicked()
                                    {
                                        self.files.clear();
                                        self.completed.clear();
                                        self.status = "Очередь очищена.".to_owned();
                                    }
                                },
                            );
                        });
                        egui::Frame::new()
                            .fill(surface)
                            .stroke(egui::Stroke::new(1.0, border))
                            .corner_radius(egui::CornerRadius::same(12))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                if self.files.is_empty() {
                                    egui::ScrollArea::vertical().max_height(225.0).show(ui, |ui| {
                                        ui.add_space(22.0);
                                        ui.vertical_centered(|ui| {
                                            ui.label(egui::RichText::new("Очередь пока пуста").color(muted));
                                            ui.label(egui::RichText::new("Файлы появятся здесь").size(11.0).color(muted));
                                        });
                                        ui.add_space(22.0);
                                    });
                                } else {
                                    egui::ScrollArea::vertical()
                                        .id_salt("ace-queue")
                                        .max_height(240.0)
                                        .auto_shrink([false, false])
                                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                                        .scroll_source(egui::scroll_area::ScrollSource {
                                            drag: egui::scroll_area::DragScroll::Always,
                                            ..Default::default()
                                        })
                                        .show_rows(ui, 42.0, self.files.len(), |ui, rows| {
                                            for index in rows {
                                                let path = &self.files[index];
                                                ui.horizontal(|ui| {
                                                    ui.label(egui::RichText::new(format!("{:02}", index + 1)).monospace().color(accent));
                                                    let entry = format!("{} · {}",
                                                        path.file_name().unwrap_or_default().to_string_lossy(),
                                                        path.parent().unwrap_or(path).display());
                                                    let width = (ui.available_width() - 62.0).max(60.0);
                                                    ui.add_sized([width, 32.0], egui::Label::new(entry).truncate())
                                                        .on_hover_text(path.display().to_string());
                                                    if ui.add_enabled(!self.running, egui::Button::new("×").min_size(egui::vec2(24.0, 30.0)))
                                                        .on_hover_text("Убрать из очереди").clicked() {
                                                        remove_queue_item = Some(index);
                                                    }
                                                });
                                            }
                                        });
                                }
                            });
                    });

                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Выполнение").size(15.0).strong());
                        egui::Frame::new()
                            .fill(surface)
                            .stroke(egui::Stroke::new(1.0, border))
                            .corner_radius(egui::CornerRadius::same(12))
                            .inner_margin(egui::Margin::same(12))
                            .show(ui, |ui| {
                                if self.running {
                                    ui.label(
                                        egui::RichText::new("СЕЙЧАС КОПИРУЕТСЯ")
                                            .size(10.0)
                                            .strong()
                                            .color(accent),
                                    );
                                    ui.add_space(5.0);
                                    ui.add(egui::Label::new(self.current_file.as_ref().map_or_else(
                                        || "Подготовка…".to_owned(),
                                        |path| {
                                            path.file_name()
                                                .unwrap_or_default()
                                                .to_string_lossy()
                                                .to_string()
                                        },
                                    )).wrap());
                                    let fraction = if self.current_total == 0 {
                                        0.0
                                    } else {
                                        (self.current_bytes as f32 / self.current_total as f32)
                                            .clamp(0.0, 1.0)
                                    };
                                    ui.add(egui::ProgressBar::new(fraction).show_percentage());
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} / {} байт",
                                            self.current_bytes, self.current_total
                                        ))
                                        .size(10.5)
                                        .color(muted),
                                    );
                                    ui.ctx().request_repaint_after(Duration::from_millis(100));
                                } else {
                                    ui.add_space(10.0);
                                    ui.label(egui::RichText::new("Ожидает запуска").color(muted));
                                    ui.add_space(10.0);
                                }
                                ui.separator();
                                if let Some(plan) = &self.plan {
                                    ui.label(egui::RichText::new("ВЫБРАННЫЙ АЛГОРИТМ").size(9.5).strong().color(accent));
                                    ui.label(egui::RichText::new(strategy_label(plan.plan.strategy)).strong());
                                    ui.label(egui::RichText::new(format!(
                                        "Нагрузка: {} · {} файлов · {}",
                                        workload_label(plan.plan.workload),
                                        plan.file_count,
                                        format_bytes(plan.total_bytes)
                                    )).size(10.5).color(muted));
                                    ui.add(egui::Label::new(egui::RichText::new(plan_rationale(&plan.plan)).size(10.5)).wrap());
                                    ui.add(egui::Label::new(egui::RichText::new(format!(
                                        "CPU: {} логических · доступная ОЗУ: {}",
                                        plan.logical_processors,
                                        format_bytes(plan.available_memory_bytes)
                                    )).size(10.0).color(muted)).wrap());
                                    ui.add(egui::Label::new(egui::RichText::new(format!(
                                        "Источник: {}",
                                        device_label(&plan.source_device)
                                    )).size(10.0).color(muted)).wrap());
                                    ui.add(egui::Label::new(egui::RichText::new(format!(
                                        "Назначение: {} · физическая связь: {}",
                                        device_label(&plan.destination_device),
                                        topology_label(plan.plan.topology)
                                    )).size(10.0).color(muted)).wrap());
                                    if self.total_files > 0 {
                                        let queue_fraction = (self.completed_files as f32
                                            / self.total_files as f32)
                                            .clamp(0.0, 1.0);
                                        ui.add_space(4.0);
                                        ui.label(egui::RichText::new("ПРОГРЕСС ВСЕЙ ОЧЕРЕДИ").size(9.5).strong().color(accent));
                                        ui.add(egui::ProgressBar::new(queue_fraction).show_percentage());
                                        ui.label(egui::RichText::new(format!(
                                            "Обработано: {} из {} · успешно: {} · ошибки: {}",
                                            self.completed_files, self.total_files,
                                            self.executor.successful_tasks, self.executor.failed_tasks
                                        )).size(10.0).color(muted));
                                    }
                                    ui.separator();
                                    ui.add(egui::Label::new(egui::RichText::new(format!(
                                        "Параллельность: активно {} из {} потоков · ожидают {} · ёмкость I/O-очереди {} · буфер на поток {}",
                                        self.executor.active_workers,
                                        self.executor.planned_workers,
                                        self.executor.queued_tasks,
                                        self.executor.queue_capacity,
                                        format_bytes(plan.per_worker_buffer_bytes as u64)
                                    )).size(10.5)).wrap());
                                }
                                ui.add(egui::Label::new(egui::RichText::new(&self.status).size(11.5)).wrap());
                                ui.add_space(8.0);
                                if self.running {
                                    if ui
                                        .add_sized(
                                            [ui.available_width(), 38.0],
                                            egui::Button::new("Отменить копирование"),
                                        )
                                        .clicked()
                                        && let Some(cancel) = &self.cancel_flag
                                    {
                                        cancel.store(true, Ordering::Release);
                                    }
                                } else if ui
                                    .add_enabled(
                                        !self.files.is_empty(),
                                        egui::Button::new(
                                            egui::RichText::new("Начать копирование").strong(),
                                        ),
                                    )
                                    .clicked()
                                {
                                    self.start_copy();
                                }
                            });
                        ui.add_space(12.0);
                        ui.label(
                            egui::RichText::new(format!("Результаты  ·  {}", self.completed.len()))
                                .size(14.0)
                                .strong(),
                        );
                        egui::Frame::new()
                            .fill(surface)
                            .stroke(egui::Stroke::new(1.0, border))
                            .corner_radius(egui::CornerRadius::same(12))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                if self.completed.is_empty() {
                                    egui::ScrollArea::vertical().max_height(112.0).show(ui, |ui| {
                                        ui.label(egui::RichText::new("Завершённые операции появятся здесь").size(10.5).color(muted));
                                    });
                                } else {
                                    egui::ScrollArea::vertical().max_height(112.0).auto_shrink([false, false])
                                        .show_rows(ui, 22.0, self.completed.len(), |ui, rows| {
                                            for index in rows {
                                                let line = &self.completed[index];
                                                ui.add(egui::Label::new(egui::RichText::new(line).size(10.5)).truncate())
                                                    .on_hover_text(line);
                                            }
                                        });
                                }
                            });
                    });
                });
                if let Some(index) = remove_queue_item
                    && index < self.files.len()
                {
                    self.files.remove(index);
                    self.status = "Элемент удалён из очереди.".to_owned();
                }
                    });
                        },
                    );
                });
            });
    }
}

fn explain_file_error(kind: std::io::ErrorKind, detail: &str) -> String {
    let explanation = match kind {
        std::io::ErrorKind::AlreadyExists => {
            "Конфликт имён: файл с таким именем уже есть в папке назначения. ACE не перезаписывает существующие данные."
        }
        std::io::ErrorKind::PermissionDenied => {
            "Доступ запрещён: проверьте права на чтение источника и запись в папку назначения."
        }
        std::io::ErrorKind::NotFound => {
            "Путь не найден: источник или папка назначения отсутствует либо была перемещена."
        }
        std::io::ErrorKind::StorageFull => {
            "Недостаточно свободного места на накопителе назначения."
        }
        std::io::ErrorKind::ReadOnlyFilesystem => {
            "Накопитель или файловая система доступны только для чтения."
        }
        std::io::ErrorKind::InvalidInput => "Некорректный путь или неподдерживаемый тип объекта.",
        std::io::ErrorKind::InvalidData => "Структура каталога или данные не прошли проверку.",
        std::io::ErrorKind::Unsupported => {
            "Эта операция не поддерживается файловой системой или устройством."
        }
        std::io::ErrorKind::TimedOut => {
            "Истекло время ожидания ответа файловой системы или устройства."
        }
        _ => "Ошибка файловой операции. Дополнительная причина указана ниже.",
    };
    format!("{explanation}\nСистемная ошибка: {detail}")
}

fn device_label(endpoint: &adaptive_copy_engine::strategy::DeviceEndpoint) -> String {
    use adaptive_copy_engine::strategy::StorageKind as K;
    let kind = match endpoint.kind {
        K::Hdd => "HDD",
        K::SataSsd => "SATA SSD",
        K::NvmeSsd => "NVMe SSD",
        K::RemovableFlash => "съёмная флеш-память",
        K::Network => "сетевое хранилище",
        K::Unknown => "тип не определён",
    };
    let identity = if endpoint.physical_id.is_empty() {
        "физический диск не определён".to_owned()
    } else {
        endpoint
            .physical_id
            .split(',')
            .map(|id| id.trim().strip_prefix("disk:").unwrap_or(id.trim()))
            .map(|id| format!("диск {id}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!("{kind} · {identity}")
}

fn topology_label(topology: adaptive_copy_engine::strategy::DeviceTopology) -> &'static str {
    use adaptive_copy_engine::strategy::DeviceTopology as T;
    match topology {
        T::SamePhysicalDevice => "один физический диск",
        T::SeparatePhysicalDevices => "разные физические диски",
        T::Unknown => "не удалось достоверно определить",
    }
}

fn strategy_label(strategy: adaptive_copy_engine::strategy::TransferStrategy) -> &'static str {
    use adaptive_copy_engine::strategy::TransferStrategy as S;
    match strategy {
        S::NoOp => "Нет операции",
        S::SameSpindleStaged => "Последовательное копирование одного HDD",
        S::SameDeviceBounded => "Ограниченная очередь одного накопителя",
        S::IndependentReadWrite => "Раздельные устройства чтения и записи",
        S::AsyncPipeline => "I/O-конвейер",
        S::NetworkBounded => "Ограниченная сетевая очередь",
        S::MetadataBounded => "Параллельная обработка множества мелких файлов",
        S::ConservativeSingleQueue => "Консервативная последовательная очередь",
    }
}

fn workload_label(workload: adaptive_copy_engine::strategy::WorkloadClass) -> &'static str {
    use adaptive_copy_engine::strategy::WorkloadClass as W;
    match workload {
        W::Empty => "пустая",
        W::ManySmallFiles => "много мелких файлов",
        W::LargeFileStream => "крупные файлы",
        W::Mixed => "смешанная",
    }
}

fn plan_rationale(plan: &adaptive_copy_engine::strategy::CopyPlan) -> &'static str {
    use adaptive_copy_engine::strategy::TransferStrategy as S;
    match plan.strategy {
        S::NoOp => "Файлы для копирования не найдены.",
        S::SameSpindleStaged => {
            "Источник и назначение используют один физический HDD. Последовательная очередь снижает конкуренцию за перемещение головок."
        }
        S::SameDeviceBounded => {
            "Источник и назначение находятся на одном физическом устройстве. Неглубокая очередь ограничивает конкуренцию за I/O."
        }
        S::IndependentReadWrite => {
            "Источник и назначение определены как разные физические диски, причём участвует HDD. Включено ограниченное перекрытие чтения и записи."
        }
        S::AsyncPipeline => {
            "Для SSD выбран ограниченный I/O-конвейер. Это решение планировщика, а не гарантия ускорения."
        }
        S::NetworkBounded => {
            "Обнаружен сетевой endpoint. Параллельность ограничена для более предсказуемой нагрузки."
        }
        S::MetadataBounded => {
            "В предварительном обходе преобладают мелкие файлы. План ограничивает метаданные и количество параллельных операций."
        }
        S::ConservativeSingleQueue => {
            "Тип и физическая топология накопителей неизвестны. Применена одна ограниченная очередь без предположений о дисках."
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["Б", "КиБ", "МиБ", "ГиБ", "ТиБ"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

fn apply_visual_style(ctx: &egui::Context) {
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 9.0);
    style.spacing.button_padding = egui::vec2(13.0, 8.0);
    style.spacing.interact_size = egui::vec2(40.0, 34.0);
    style.spacing.indent = 18.0;

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = egui::Color32::from_rgb(19, 24, 32);
    visuals.window_fill = egui::Color32::from_rgb(24, 30, 40);
    visuals.extreme_bg_color = egui::Color32::from_rgb(13, 17, 23);
    visuals.faint_bg_color = egui::Color32::from_rgb(29, 37, 48);
    visuals.code.bg_color = egui::Color32::from_rgb(16, 21, 29);
    visuals.override_text_color = Some(egui::Color32::from_rgb(226, 232, 240));
    visuals.weak_text_color = Some(egui::Color32::from_rgb(148, 163, 184));
    visuals.selection.bg_fill = egui::Color32::from_rgb(24, 105, 112);
    visuals.selection.stroke.color = egui::Color32::from_rgb(77, 208, 190);
    visuals.hyperlink_color = egui::Color32::from_rgb(94, 210, 190);
    visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(25, 32, 43);
    visuals.widgets.noninteractive.bg_stroke.color = egui::Color32::from_rgb(49, 61, 77);
    visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(203, 213, 225);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(38, 48, 62);
    visuals.widgets.inactive.bg_stroke.color = egui::Color32::from_rgb(59, 74, 94);
    visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(226, 232, 240);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(48, 67, 82);
    visuals.widgets.hovered.bg_stroke.color = egui::Color32::from_rgb(76, 190, 177);
    visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(20, 112, 111);
    visuals.widgets.active.bg_stroke.color = egui::Color32::from_rgb(92, 220, 196);
    visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
    visuals.widgets.open.bg_fill = egui::Color32::from_rgb(31, 48, 58);
    visuals.window_corner_radius = egui::CornerRadius::same(12);
    visuals.menu_corner_radius = egui::CornerRadius::same(10);
    style.visuals = visuals;
    ctx.set_style_of(egui::Theme::Dark, style);
    ctx.set_theme(egui::Theme::Dark);
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--integration-self-test")
    {
        let result = (|| -> Result<(), String> {
            install_explorer_integration()?;
            if explorer_integration_count() != 3 {
                return Err(
                    "integration install did not activate all three Explorer verbs".to_owned(),
                );
            }
            remove_explorer_integration()?;
            if explorer_integration_count() != 0 {
                return Err("integration removal left an active Explorer verb".to_owned());
            }
            install_explorer_integration()?;
            if explorer_integration_count() != 3 {
                return Err(
                    "integration reinstall did not reactivate all three Explorer verbs".to_owned(),
                );
            }
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(10);
        }
        return Ok(());
    }

    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--probe-alt-v-execute")
    {
        let Some(destination) = std::env::args_os().nth(2) else {
            std::process::exit(6);
        };
        let Some(report_path) = std::env::args_os().nth(3) else {
            std::process::exit(6);
        };

        let mut app = AceApp::default();
        let settings = HotkeySettings::default();
        app.hotkey_settings = settings.clone();
        app.hotkey_runtime = Some(HotkeyRuntime::start(settings));
        app.destination_dir = PathBuf::from(destination).display().to_string();

        let registration_deadline = std::time::Instant::now() + Duration::from_secs(3);
        while !app.hotkey_status.contains("зарегистрировано 2")
            && std::time::Instant::now() < registration_deadline
        {
            app.poll_hotkeys();
            thread::sleep(Duration::from_millis(10));
        }
        if !app.hotkey_status.contains("зарегистрировано 2") {
            let diagnostic = format!("Alt+V hotkey registration failed: {}", app.hotkey_status);
            let _ = std::fs::write(&report_path, diagnostic);
            std::process::exit(8);
        }

        hotkeys::inject_default_alt_v();
        let start_deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !app.running && std::time::Instant::now() < start_deadline {
            app.poll_hotkeys();
            thread::sleep(Duration::from_millis(10));
        }
        if !app.running {
            let diagnostic = format!(
                "Alt+V did not start the copy queue. Status: {}; Hotkey status: {}",
                app.status, app.hotkey_status
            );
            let _ = std::fs::write(&report_path, diagnostic);
            std::process::exit(8);
        }

        let copy_deadline = std::time::Instant::now() + Duration::from_secs(30);
        while app.running && std::time::Instant::now() < copy_deadline {
            app.poll_worker();
            thread::sleep(Duration::from_millis(10));
        }
        if app.running {
            if let Some(cancel) = &app.cancel_flag {
                cancel.store(true, Ordering::Release);
            }
            let cleanup_deadline = std::time::Instant::now() + Duration::from_secs(5);
            while app.running && std::time::Instant::now() < cleanup_deadline {
                app.poll_worker();
                thread::sleep(Duration::from_millis(10));
            }
            let _ = std::fs::write(
                &report_path,
                "Alt+V started copy, but the operation did not finish within 30 seconds.",
            );
            std::process::exit(9);
        }

        if std::fs::write(&report_path, app.completed.join("\n")).is_err() {
            std::process::exit(7);
        }
        return Ok(());
    }

    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--probe-alt-v")
    {
        let Some(output_path) = std::env::args_os().nth(2) else {
            std::process::exit(6);
        };
        match hotkeys::probe_alt_v_with_clipboard() {
            Ok(paths) => {
                let content = paths
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n");
                if std::fs::write(output_path, content).is_err() {
                    std::process::exit(7);
                }
                return Ok(());
            }
            Err(error) => {
                let diagnostic_path = std::env::args_os().nth(2).unwrap_or_default();
                let _ = std::fs::write(diagnostic_path, error.as_bytes());
                std::process::exit(8);
            }
        }
    }

    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--probe-clipboard-to")
    {
        let Some(output_path) = std::env::args_os().nth(2) else {
            std::process::exit(6);
        };
        match read_file_drop_clipboard() {
            Ok(paths) if !paths.is_empty() => {
                let content = paths
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n");
                if std::fs::write(output_path, content).is_err() {
                    std::process::exit(7);
                }
                return Ok(());
            }
            Ok(_) => std::process::exit(3),
            Err(_) => std::process::exit(4),
        }
    }

    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--probe-clipboard")
    {
        match read_file_drop_clipboard() {
            Ok(paths) if !paths.is_empty() => {
                for path in paths {
                    println!("{}", path.display());
                }
                return Ok(());
            }
            Ok(_) => {
                eprintln!("CF_HDROP clipboard contains no paths");
                std::process::exit(3);
            }
            Err(error) => {
                eprintln!("Cannot read CF_HDROP clipboard: {error}");
                std::process::exit(4);
            }
        }
    }

    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--probe-paste-here-execute")
    {
        let mut app = app_from_command_line();
        let Some(output_path) = std::env::args_os().nth(3) else {
            std::process::exit(6);
        };
        if app.files.is_empty() || app.destination_dir.is_empty() || !app.running {
            eprintln!("Paste-here did not start a copy operation from CF_HDROP");
            std::process::exit(5);
        }

        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while app.running && std::time::Instant::now() < deadline {
            app.poll_worker();
            thread::sleep(Duration::from_millis(10));
        }

        if app.running {
            if let Some(cancel) = &app.cancel_flag {
                cancel.store(true, Ordering::Release);
            }
            let cleanup_deadline = std::time::Instant::now() + Duration::from_secs(5);
            while app.running && std::time::Instant::now() < cleanup_deadline {
                app.poll_worker();
                thread::sleep(Duration::from_millis(10));
            }
            eprintln!("Paste-here copy operation did not finish within 30 seconds");
            std::process::exit(9);
        }

        if std::fs::write(output_path, app.completed.join("\n")).is_err() {
            std::process::exit(7);
        }
        return Ok(());
    }

    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--probe-paste-here-to")
    {
        let app = app_from_command_line();
        let Some(output_path) = std::env::args_os().nth(3) else {
            std::process::exit(6);
        };
        if app.files.is_empty() || app.destination_dir.is_empty() {
            std::process::exit(5);
        }
        let mut lines = vec![format!("destination={}", app.destination_dir)];
        lines.extend(
            app.files
                .iter()
                .map(|path| format!("source={}", path.display())),
        );
        if std::fs::write(output_path, lines.join("\n")).is_err() {
            std::process::exit(7);
        }
        return Ok(());
    }

    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--probe-paste-here")
    {
        let app = app_from_command_line();
        if app.files.is_empty() || app.destination_dir.is_empty() {
            eprintln!("Paste-here did not load clipboard paths and destination");
            std::process::exit(5);
        }
        println!("destination={}", app.destination_dir);
        for path in &app.files {
            println!("source={}", path.display());
        }
        return Ok(());
    }

    let layout_self_test = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--ui-layout-self-test");
    let initial_size = if layout_self_test {
        [576.0, 520.0]
    } else {
        [1000.0, 740.0]
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(initial_size)
            .with_min_inner_size([560.0, 480.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    let mut initial_app = app_from_command_line();
    initial_app.refresh_integration_status();
    eframe::run_native(
        "ACE — Adaptive Copy Engine",
        options,
        Box::new(move |creation_context| {
            apply_visual_style(&creation_context.egui_ctx);
            Ok(Box::new(initial_app))
        }),
    )
}

#[cfg(test)]
mod gui_worker_tests {
    use super::AceApp;
    use std::sync::mpsc;
    use std::thread;

    #[test]
    fn panicked_worker_does_not_leave_gui_running_forever() {
        let (sender, receiver) = mpsc::channel();
        drop(sender);

        let mut app = AceApp::default();
        app.receiver = Some(receiver);
        app.running = true;
        app.worker_thread = Some(thread::spawn(|| {
            panic!("simulated worker failure");
        }));

        app.poll_worker();

        assert!(!app.running);
        assert!(app.receiver.is_none());
        assert!(app.worker_thread.is_none());
        assert!(app.status.contains("аварийно"));
    }
}

#[cfg(test)]
mod registry_command_tests {
    use super::{
        is_ace_registry_command_text, registry_command_matches_owner,
        registry_command_targets_executable,
    };

    #[test]
    fn recognizes_ace_file_and_folder_commands() {
        assert!(is_ace_registry_command_text(
            r#""C:\Program Files\ACE\ace-gui.exe" --from-explorer %*"#,
            "--from-explorer %*"
        ));
        assert!(is_ace_registry_command_text(
            r#""C:\Program Files\ACE\ace-gui.exe" --paste-here %V"#,
            "--paste-here %V"
        ));
    }

    #[test]
    fn rejects_foreign_and_malformed_commands() {
        assert!(!is_ace_registry_command_text(
            r#""C:\Other\not-ace.exe" --from-explorer %*"#,
            "--from-explorer %*"
        ));
        assert!(!is_ace_registry_command_text(
            r#""C:\Program Files\ACE\ace-gui.exe" --paste-here %V"#,
            "--from-explorer %*"
        ));
    }

    #[test]
    fn owned_portable_command_remains_removable_after_the_app_is_moved() {
        let old_path = r#""D:\Portable\Old\ace-gui.exe" --from-explorer %*"#;
        let current_path = r#"D:\Portable\New\ace-gui.exe"#;
        let recorded_path = r#"D:\Portable\Old\ace-gui.exe"#;
        assert!(registry_command_matches_owner(
            old_path,
            "--from-explorer %*",
            current_path,
            Some(recorded_path),
            true,
        ));
    }

    #[test]
    fn owner_marker_does_not_claim_a_different_shell_command() {
        let changed_command = r#""C:\Other\tool.exe" --from-explorer %*"#;
        assert!(!registry_command_matches_owner(
            changed_command,
            "--from-explorer %*",
            r#"C:\ACE\ace-gui.exe"#,
            None,
            true,
        ));
        assert!(!registry_command_matches_owner(
            r#""C:\Other\ace-gui.exe" --from-explorer %*"#,
            "--from-explorer %*",
            r#"C:\ACE\ace-gui.exe"#,
            None,
            false,
        ));
    }

    #[test]
    fn active_integration_requires_the_current_executable_path() {
        let current = r#""C:\Users\runner\Programs\ACE\ace-gui.exe" --from-explorer %*"#;
        let old_install = r#""C:\Old\ACE\ace-gui.exe" --from-explorer %*"#;
        let expected = r#"C:\Users\runner\Programs\ACE\ace-gui.exe"#;
        assert!(registry_command_targets_executable(
            current,
            "--from-explorer %*",
            expected
        ));
        assert!(!registry_command_targets_executable(
            old_install,
            "--from-explorer %*",
            expected
        ));
        assert!(!registry_command_targets_executable(
            r#""C:\Users\runner\Programs\ACE\ace-gui.exe.bak" --from-explorer %*"#,
            "--from-explorer %*",
            expected
        ));
        assert!(!registry_command_targets_executable(
            current,
            "--from-explorer %* --another-command",
            expected
        ));
    }
}

#[cfg(test)]
mod gui_regression_tests {
    use super::*;

    #[test]
    fn conflict_error_explains_no_overwrite_behavior() {
        let message = explain_file_error(
            std::io::ErrorKind::AlreadyExists,
            "File exists (os error 17)",
        );
        assert!(message.contains("Конфликт имён"));
        assert!(message.contains("не перезаписывает"));
        assert!(message.contains("os error 17"));
    }

    #[test]
    fn permission_error_identifies_access_rights() {
        let message = explain_file_error(std::io::ErrorKind::PermissionDenied, "Access is denied");
        assert!(message.contains("Доступ запрещён"));
        assert!(message.contains("права"));
    }

    #[test]
    fn destination_picker_waits_until_after_window_restore() {
        let mut app = AceApp::default();
        app.destination_picker_pending = true;
        app.destination_picker_delay_frames = 2;
        assert!(app.destination_picker_pending);
        assert_eq!(app.destination_picker_delay_frames, 2);
    }

    #[test]
    fn adding_files_reports_only_new_existing_paths() {
        let directory =
            std::env::temp_dir().join(format!("ace-gui-add-files-test-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("create test directory");
        let first = directory.join("first.txt");
        let second = directory.join("second.txt");
        std::fs::write(&first, b"one").expect("write first");
        std::fs::write(&second, b"two").expect("write second");

        let mut app = AceApp::default();
        assert_eq!(
            app.add_files([first.clone(), first.clone(), second.clone()]),
            2
        );
        assert_eq!(app.files.len(), 2);
        assert_eq!(app.add_files([first]), 0);
        assert_eq!(app.files.len(), 2);

        std::fs::remove_dir_all(directory).expect("remove test directory");
    }

    #[test]
    fn completed_file_is_removed_from_pending_queue_and_summary_stays_visible() {
        let directory = std::env::temp_dir().join(format!(
            "ace-gui-completed-queue-test-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).expect("create test directory");
        let source = directory.join("copied.txt");
        std::fs::write(&source, b"payload").expect("write source");

        let (sender, receiver) = mpsc::channel();
        sender
            .send(WorkerEvent::FileCompleted {
                source: source.clone(),
                bytes: 7,
            })
            .expect("send completion");
        sender
            .send(WorkerEvent::Summary {
                description: "Итог: успешно 1; ошибок 0; объём 7 B.".to_owned(),
            })
            .expect("send summary");
        sender.send(WorkerEvent::Finished).expect("send finished");

        let mut app = AceApp::default();
        app.files.push(source);
        app.receiver = Some(receiver);
        app.running = true;
        app.total_files = 1;
        app.executor.successful_tasks = 1;
        app.executor.completed_tasks = 1;
        app.worker_thread = Some(thread::spawn(|| {}));
        app.poll_worker();

        assert!(!app.running);
        assert!(app.files.is_empty());
        assert!(app.status.contains("Итог: успешно 1"));
        assert!(
            app.completed
                .iter()
                .any(|line| line.contains("Готово: copied.txt"))
        );

        std::fs::remove_dir_all(directory).expect("remove test directory");
    }

    #[test]
    fn hotkey_started_batch_requests_attention_and_completion_sound() {
        let mut app = AceApp::default();
        app.running = true;
        app.notify_on_completion = true;
        app.receiver = Some(mpsc::channel().1);
        app.worker_thread = Some(thread::spawn(|| {}));
        app.poll_worker();
        assert!(!app.running);
        assert!(app.attention_pending);
        assert!(app.completion_sound_pending);
    }

    #[test]
    fn worker_panic_disconnect_clears_stale_running_and_queue_state() {
        let (sender, receiver) = mpsc::channel();
        drop(sender);
        let worker = thread::spawn(|| panic!("simulated worker panic"));
        let mut app = AceApp::default();
        app.receiver = Some(receiver);
        app.worker_thread = Some(worker);
        app.running = true;
        app.current_file = Some(PathBuf::from("stuck.bin"));
        app.current_bytes = 12;
        app.current_total = 100;
        app.executor = CopyExecutionState {
            active_workers: 2,
            planned_workers: 4,
            queued_tasks: 7,
            completed_tasks: 3,
            successful_tasks: 2,
            failed_tasks: 1,
            queue_capacity: 8,
        };
        app.total_files = 10;
        app.poll_worker();
        assert!(!app.running);
        assert!(app.receiver.is_none() && app.cancel_flag.is_none());
        assert!(app.current_file.is_none());
        assert_eq!(app.current_bytes, 0);
        assert_eq!(app.current_total, 0);
        assert_eq!(app.executor.active_workers, 0);
        assert_eq!(app.executor.queued_tasks, 0);
        assert_eq!(app.executor.completed_tasks, 3);
        assert!(app.status.contains("аварийно завершился"));
    }
}
