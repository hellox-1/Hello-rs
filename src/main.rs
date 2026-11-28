use hello_rs::app::HelloRsApp;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let initial_path = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Hello-rs")
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Hello-rs",
        options,
        Box::new(move |_creation_context| Ok(Box::new(HelloRsApp::new(initial_path)))),
    )
}
