use std::path::PathBuf;

use eframe::egui::{self, Key, TextStyle};

use crate::document::Document;

enum PendingAction {
    Open(PathBuf),
    New,
    Quit,
}

pub struct HelloRsApp {
    document: Document,
    status: String,
    pending_action: Option<PendingAction>,
}

impl HelloRsApp {
    pub fn new(path: Option<PathBuf>) -> Self {
        let mut app = Self {
            document: Document::new(),
            status: String::from("Ready"),
            pending_action: None,
        };
        if let Some(path) = path {
            app.open_path(path);
        }
        app
    }

    fn request_action(&mut self, action: PendingAction, ctx: &egui::Context) {
        if self.document.is_dirty() {
            self.pending_action = Some(action);
        } else {
            self.apply_action(action, ctx);
        }
    }

    fn apply_action(&mut self, action: PendingAction, ctx: &egui::Context) {
        match action {
            PendingAction::Open(path) => self.open_path(path),
            PendingAction::New => {
                self.document = Document::new();
                self.status = String::from("New file");
            }
            PendingAction::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    fn open_path(&mut self, path: PathBuf) {
        match Document::open(&path) {
            Ok(document) => {
                self.document = document;
                self.status = format!("Opened {}", path.display());
            }
            Err(error) => {
                self.status = format!("Could not open {}: {error}", path.display());
            }
        }
    }

    fn save(&mut self) -> bool {
        let path = self.document.path().map(PathBuf::from);
        match path {
            Some(path) => self.save_to(path),
            None => self.save_as(),
        }
    }

    fn save_as(&mut self) -> bool {
        let mut dialog = rfd::FileDialog::new();
        if let Some(path) = self.document.path() {
            if let Some(parent) = path.parent() {
                dialog = dialog.set_directory(parent);
            }
            if let Some(name) = path.file_name() {
                dialog = dialog.set_file_name(name.to_string_lossy());
            }
        } else {
            dialog = dialog.set_file_name("untitled.txt");
        }

        match dialog.save_file() {
            Some(path) => self.save_to(path),
            None => false,
        }
    }

    fn save_to(&mut self, path: PathBuf) -> bool {
        match self.document.save(&path) {
            Ok(()) => {
                self.status = format!("Saved {}", path.display());
                true
            }
            Err(error) => {
                self.status = format!("Could not save {}: {error}", path.display());
                false
            }
        }
    }

    fn show_unsaved_dialog(&mut self, ctx: &egui::Context) {
        egui::Window::new("Unsaved changes")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("Save your changes before continuing?");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() && self.save() {
                        if let Some(action) = self.pending_action.take() {
                            self.apply_action(action, ctx);
                        }
                    }
                    if ui.button("Discard").clicked() {
                        if let Some(action) = self.pending_action.take() {
                            self.apply_action(action, ctx);
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.pending_action = None;
                    }
                });
            });
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let save = ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, Key::S));
        let save_as = ctx.input_mut(|input| {
            input.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, Key::S)
        });
        let open = ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, Key::O));
        let new_file = ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, Key::N));
        let quit = ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, Key::Q));

        if save_as {
            self.save_as();
        } else if save {
            self.save();
        }
        if open {
            self.choose_file(ctx);
        }
        if new_file {
            self.request_action(PendingAction::New, ctx);
        }
        if quit {
            self.request_action(PendingAction::Quit, ctx);
        }
    }

    fn choose_file(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new().pick_file() {
            self.request_action(PendingAction::Open(path), ctx);
        }
    }
}

impl eframe::App for HelloRsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|input| input.viewport().close_requested()) && self.document.is_dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending_action = Some(PendingAction::Quit);
        }
        self.handle_shortcuts(ctx);

        egui::TopBottomPanel::top("toolbar")
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(35, 38, 45)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Hello-rs");
                    ui.separator();
                    if ui.button("New").clicked() {
                        self.request_action(PendingAction::New, ctx);
                    }
                    if ui.button("Open").clicked() {
                        self.choose_file(ctx);
                    }
                    if ui.button("Save").clicked() {
                        self.save();
                    }
                    if ui.button("Save As").clicked() {
                        self.save_as();
                    }
                    if ui.button("Quit").clicked() {
                        self.request_action(PendingAction::Quit, ctx);
                    }
                });
            });

        egui::TopBottomPanel::bottom("status")
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(35, 38, 45)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(if self.document.is_dirty() {
                        "Modified"
                    } else {
                        "Saved"
                    });
                    ui.separator();
                    ui.label(
                        self.document
                            .path()
                            .map(|path| path.display().to_string())
                            .unwrap_or_else(|| "Untitled".to_string()),
                    );
                    ui.separator();
                    ui.label(&self.status);
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(24, 26, 31)))
            .show(ctx, |ui| {
                let editor = egui::TextEdit::multiline(self.document.text_mut())
                    .font(TextStyle::Monospace)
                    .code_editor()
                    .desired_width(f32::INFINITY);
                ui.add_sized(ui.available_size(), editor);
            });

        if self.pending_action.is_some() {
            self.show_unsaved_dialog(ctx);
        }
    }
}
