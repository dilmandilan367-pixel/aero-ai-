#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod app;
mod artwork;
mod provider;
mod speech;
mod storage;
mod widgets;
use eframe::egui;

fn diagnostic(message: &str) {
    if let Some(path) = std::env::var_os("AERO_DIAGNOSTIC_PATH") {
        let _ = std::fs::write(path, message);
    }
}
fn main() -> eframe::Result {
    std::panic::set_hook(Box::new(|info| {
        diagnostic(&format!("Startup panic: {info}"));
    }));
    let image = image::load_from_memory(include_bytes!("../assets/aero.png"))
        .expect("embedded icon").to_rgba8();
    let (width, height) = image.dimensions();
    let icon = egui::IconData { rgba: image.into_raw(), width, height };
    let size = if !storage::load().setup_complete { [740.0, 570.0] } else { [160.0, 52.0] };
    let viewport = egui::ViewportBuilder::default()
        .with_title("AERO AI").with_inner_size(size).with_resizable(false)
        .with_decorations(false).with_transparent(true).with_always_on_top().with_icon(icon);
    let options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Wgpu, ..Default::default() };
    let result = eframe::run_native("AERO AI", options, Box::new(|cc| {
        Ok(Box::new(app::AeroApp::new(cc)))
    }));
    if let Err(ref error) = result { diagnostic(&format!("Native window failed: {error}")); }
    result
}
