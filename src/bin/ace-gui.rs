use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use adaptive_copy_engine::copy_job::{copy_directory_with_progress, copy_file_with_progress};
use eframe::egui;
use rfd::FileDialog;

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
        message: String,
    },
    Cancelled,
    Finished,
}

#[derive(Default)]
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
        "--paste-here" => {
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

    let _clipboard = Clipboard::new_attempts(10).map_err(|error| format!("{error:?}"))?;
    let mut paths = Vec::<String>::new();
    FileList
        .read_clipboard(&mut paths)
        .map_err(|error| format!("{error:?}"))?;
    Ok(paths.into_iter().map(PathBuf::from).collect())
}

impl AceApp {
    fn new() -> Self {
        Self {
            status: "Добавьте файлы или перетащите их в окно ACE.".to_owned(),
            ..Self::default()
        }
    }

    fn add_files(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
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
    }

    fn start_copy(&mut self) {
        if self.running {
            return;
        }
        let destination = PathBuf::from(self.destination_dir.trim());
        if !destination.is_dir() {
            self.status = "Выберите существующую папку назначения.".to_owned();
            return;
        }
        if self.files.is_empty() {
            self.status = "Сначала добавьте хотя бы один файл.".to_owned();
            return;
        }

        let files = self.files.clone();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel_flag);
        let (sender, receiver) = mpsc::channel();

        self.receiver = Some(receiver);
        self.cancel_flag = Some(cancel_flag);
        self.running = true;
        self.completed.clear();
        self.current_file = None;
        self.current_bytes = 0;
        self.current_total = 0;
        self.status = "Копирование запущено.".to_owned();

        let spawn = thread::Builder::new()
            .name("ace-copy-worker".to_owned())
            .spawn(move || {
                run_copy_queue(files, destination, worker_cancel, sender);
            });

        if let Err(error) = spawn {
            self.running = false;
            self.receiver = None;
            self.cancel_flag = None;
            self.status = format!("Не удалось запустить поток копирования: {error}");
        }
    }

    fn poll_worker(&mut self) {
        let events: Vec<WorkerEvent> = self
            .receiver
            .as_ref()
            .map(|receiver| receiver.try_iter().collect())
            .unwrap_or_default();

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
                    self.current_file = None;
                }
                WorkerEvent::FileFailed { source, message } => {
                    self.completed.push(format!(
                        "Ошибка: {} — {message}",
                        source.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    self.current_file = None;
                }
                WorkerEvent::Cancelled => {
                    self.status =
                        "Отмена запрошена; завершается безопасная очистка временного файла."
                            .to_owned();
                }
                WorkerEvent::Finished => {
                    self.running = false;
                    self.receiver = None;
                    self.cancel_flag = None;
                    if self.status.starts_with("Отмена") {
                        self.status =
                            "Операция отменена. Уже завершённые файлы сохранены.".to_owned();
                    } else {
                        self.status = "Очередь обработки завершена.".to_owned();
                    }
                }
            }
        }
    }
}

fn run_copy_queue(
    files: Vec<PathBuf>,
    destination_dir: PathBuf,
    cancelled: Arc<AtomicBool>,
    sender: Sender<WorkerEvent>,
) {
    for source in files {
        if cancelled.load(Ordering::Acquire) {
            let _ = sender.send(WorkerEvent::Cancelled);
            break;
        }

        let Some(file_name) = source.file_name() else {
            let _ = sender.send(WorkerEvent::FileFailed {
                source,
                message: "у пути отсутствует имя файла".to_owned(),
            });
            continue;
        };
        let destination = destination_dir.join(file_name);
        let progress_sender = sender.clone();

        let result = match fs::symlink_metadata(&source) {
            Ok(metadata) if metadata.is_dir() => copy_directory_with_progress(
                &source,
                &destination,
                &cancelled,
                |relative, copied, total| {
                    let display_path = source.join(relative);
                    let _ = progress_sender.send(WorkerEvent::Progress {
                        source: display_path,
                        copied,
                        total,
                    });
                },
            )
            .map(|report| report.bytes_copied),
            Ok(metadata) if metadata.is_file() => {
                copy_file_with_progress(&source, &destination, &cancelled, |copied, total| {
                    let _ = progress_sender.send(WorkerEvent::Progress {
                        source: source.clone(),
                        copied,
                        total,
                    });
                })
                .map(|report| report.bytes_copied)
            }
            Ok(_) => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "source is not a regular file or directory",
            )),
            Err(error) => Err(error),
        };

        match result {
            Ok(bytes) => {
                let _ = sender.send(WorkerEvent::FileCompleted { source, bytes });
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                let _ = sender.send(WorkerEvent::Cancelled);
                break;
            }
            Err(error) => {
                let _ = sender.send(WorkerEvent::FileFailed {
                    source,
                    message: error.to_string(),
                });
            }
        }
    }

    let _ = sender.send(WorkerEvent::Finished);
}

impl eframe::App for AceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_worker();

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

        ui.vertical(|ui| {
            ui.heading("Adaptive Copy Engine");
            ui.label("ACE — безопасное и адаптивное копирование файлов");
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.running, egui::Button::new("Добавить файлы"))
                    .clicked()
                    && let Some(paths) = FileDialog::new().pick_files()
                {
                    self.add_files(paths);
                }
                if ui
                    .add_enabled(!self.running, egui::Button::new("Папка назначения"))
                    .clicked()
                    && let Some(path) = FileDialog::new().pick_folder()
                {
                    self.destination_dir = path.display().to_string();
                }
                if ui
                    .add_enabled(!self.running, egui::Button::new("Очистить очередь"))
                    .clicked()
                {
                    self.files.clear();
                    self.completed.clear();
                    self.status = "Очередь очищена.".to_owned();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Назначение:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.destination_dir)
                        .desired_width(ui.available_width())
                        .hint_text("Выберите папку назначения"),
                );
            });

            let available = ui.available_width();
            let drop_frame = egui::Frame::group(ui.style());
            drop_frame.show(ui, |ui| {
                ui.set_min_width(available);
                ui.set_min_height(70.0);
                ui.vertical_centered(|ui| {
                    ui.label("Перетащите файлы сюда из Проводника");
                    ui.label("Также можно добавить файлы кнопкой выше.");
                });
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading(format!("Очередь ({})", self.files.len()));
                if self.running {
                    if ui.button("Отменить").clicked()
                        && let Some(cancel) = &self.cancel_flag
                    {
                        cancel.store(true, Ordering::Release);
                    }
                } else if ui.button("Начать копирование").clicked() {
                    self.start_copy();
                }
            });

            egui::ScrollArea::vertical()
                .max_height(190.0)
                .show(ui, |ui| {
                    for (index, path) in self.files.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}.", index + 1));
                            ui.label(path.display().to_string());
                        });
                    }
                });

            if self.running {
                ui.add_space(6.0);
                ui.label(self.current_file.as_ref().map_or_else(
                    || "Подготовка…".to_owned(),
                    |path| path.display().to_string(),
                ));
                let fraction = if self.current_total == 0 {
                    0.0
                } else {
                    (self.current_bytes as f32 / self.current_total as f32).clamp(0.0, 1.0)
                };
                ui.add(
                    egui::ProgressBar::new(fraction)
                        .show_percentage()
                        .text(format!(
                            "{} / {} байт текущего файла",
                            self.current_bytes, self.current_total
                        )),
                );
                ui.ctx().request_repaint_after(Duration::from_millis(100));
            }

            ui.separator();
            ui.label(&self.status);
            ui.heading("Результаты");
            egui::ScrollArea::vertical()
                .max_height(150.0)
                .show(ui, |ui| {
                    for line in &self.completed {
                        ui.label(line);
                    }
                });
        });
    }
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
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 640.0])
            .with_min_inner_size([720.0, 480.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    let initial_app = app_from_command_line();
    eframe::run_native(
        "ACE — Adaptive Copy Engine",
        options,
        Box::new(move |creation_context| {
            apply_visual_style(&creation_context.egui_ctx);
            Ok(Box::new(initial_app))
        }),
    )
}
