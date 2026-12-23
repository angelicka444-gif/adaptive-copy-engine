struct AceApp {
    files: Vec<PathBuf>,
    destination_dir: String,
    status: String,
    current_file: Option<PathBuf>,
    current_bytes: u64,
    current_total: u64,
    completed: Vec<String>,
    receiver: Option<Receiver<WorkerEvent>>,
    cancel_flag: Option<Arc<AtomicBool>>,
    running: bool,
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
        "--paste-here" | "--probe-paste-here" => {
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
                        app.status = "Файлы из буфера обмена готовы. Нажмите «Начать копирование»."
                            .to_owned();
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
        _ => {
            app.status = "Неизвестный параметр запуска. Используйте обычный запуск ACE.".to_owned();
        }
    }

    app
}

#[cfg(windows)]
fn read_file_drop_clipboard() -> Result<Vec<PathBuf>, String> {
    use clipboard_win::{Clipboard, Getter, formats::FileList};
