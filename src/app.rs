use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use eframe::egui::{self, Key, TextStyle};

use crate::document::Document;

const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/hellox-1/Hello-rs/releases/latest";

enum PendingAction {
    Open(PathBuf),
    New,
    Quit,
}

struct ReleaseInfo {
    version: semver::Version,
    url: String,
}

enum UpdateStatus {
    Checking,
    Available(ReleaseInfo),
    UpToDate,
    NoReleases,
    Failed(String),
}

pub struct HelloRsApp {
    document: Document,
    status: String,
    pending_action: Option<PendingAction>,
    update_status: Option<UpdateStatus>,
    update_receiver: Option<Receiver<Result<Option<ReleaseInfo>, String>>>,
    update_check_started: bool,
}

impl HelloRsApp {
    pub fn new(path: Option<PathBuf>) -> Self {
        let mut app = Self {
            document: Document::new(),
            status: String::from("Ready"),
            pending_action: None,
            update_status: None,
            update_receiver: None,
            update_check_started: false,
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

    fn check_for_updates(&mut self, ctx: &egui::Context) {
        if matches!(self.update_status, Some(UpdateStatus::Checking)) {
            return;
        }

        self.update_status = Some(UpdateStatus::Checking);
        let (sender, receiver) = mpsc::channel();
        self.update_receiver = Some(receiver);
        let ctx = ctx.clone();

        thread::spawn(move || {
            let result = fetch_latest_release();
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }

    fn receive_update_check(&mut self) {
        let result = match self.update_receiver.as_ref().map(Receiver::try_recv) {
            Some(Ok(result)) => result,
            Some(Err(mpsc::TryRecvError::Empty)) => return,
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                Err("Update check stopped unexpectedly.".to_string())
            }
            None => return,
        };
        self.update_receiver = None;

        self.update_status = Some(match result {
            Ok(Some(release)) if release.version > app_version() => {
                UpdateStatus::Available(release)
            }
            Ok(Some(_)) => UpdateStatus::UpToDate,
            Ok(None) => UpdateStatus::NoReleases,
            Err(error) => UpdateStatus::Failed(error),
        });
    }

    fn show_update_notice(&mut self, ctx: &egui::Context) {
        let Some(status) = &self.update_status else {
            return;
        };

        let mut dismiss = false;
        egui::TopBottomPanel::top("update_notice")
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(44, 49, 59)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| match status {
                    UpdateStatus::Checking => {
                        ui.spinner();
                        ui.label("Checking for updates...");
                    }
                    UpdateStatus::Available(release) => {
                        ui.label(format!("Hello-rs {} is available.", release.version));
                        if ui.button("View release").clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab(&release.url));
                        }
                        dismiss = ui.button("Dismiss").clicked();
                    }
                    UpdateStatus::UpToDate => {
                        ui.label("Hello-rs is up to date.");
                        dismiss = ui.button("Dismiss").clicked();
                    }
                    UpdateStatus::NoReleases => {
                        ui.label("No releases have been published yet.");
                        dismiss = ui.button("Dismiss").clicked();
                    }
                    UpdateStatus::Failed(error) => {
                        ui.label(format!("Update check failed: {error}"));
                        dismiss = ui.button("Dismiss").clicked();
                    }
                });
            });

        if dismiss {
            self.update_status = None;
        }
    }
}

impl eframe::App for HelloRsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.update_check_started {
            self.update_check_started = true;
            self.check_for_updates(ctx);
        }
        self.receive_update_check();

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
                    if ui
                        .add_enabled(
                            !matches!(self.update_status, Some(UpdateStatus::Checking)),
                            egui::Button::new("Check for updates"),
                        )
                        .clicked()
                    {
                        self.check_for_updates(ctx);
                    }
                });
            });

        self.show_update_notice(ctx);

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

fn app_version() -> semver::Version {
    semver::Version::parse(env!("CARGO_PKG_VERSION"))
        .expect("Cargo package version must be valid semantic versioning")
}

fn fetch_latest_release() -> Result<Option<ReleaseInfo>, String> {
    let response = match ureq::get(LATEST_RELEASE_URL)
        .set("User-Agent", "Hello-rs")
        .timeout(Duration::from_secs(10))
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::Status(404, _)) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let release: serde_json::Value = response
        .into_json()
        .map_err(|error| format!("Could not read release information: {error}"))?;

    parse_release_info(release).map(Some)
}

fn parse_release_info(release: serde_json::Value) -> Result<ReleaseInfo, String> {
    let tag = release["tag_name"]
        .as_str()
        .ok_or_else(|| "The latest release has no version tag.".to_string())?;
    let version = semver::Version::parse(tag.strip_prefix('v').unwrap_or(tag))
        .map_err(|error| format!("Invalid release version '{tag}': {error}"))?;
    let url = release["html_url"]
        .as_str()
        .ok_or_else(|| "The latest release has no release page URL.".to_string())?
        .to_string();
    if !url.starts_with("https://github.com/hellox-1/Hello-rs/releases/") {
        return Err("The latest release has an unexpected URL.".to_string());
    }

    Ok(ReleaseInfo { version, url })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_tagged_release_and_validates_release_url() {
        let release = parse_release_info(json!({
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/hellox-1/Hello-rs/releases/tag/v0.2.0"
        }))
        .expect("valid release should parse");

        assert_eq!(release.version, semver::Version::new(0, 2, 0));
    }

    #[test]
    fn rejects_release_urls_outside_the_project() {
        let result = parse_release_info(json!({
            "tag_name": "v0.2.0",
            "html_url": "https://example.com/download"
        }));

        assert!(result.is_err());
    }
}
