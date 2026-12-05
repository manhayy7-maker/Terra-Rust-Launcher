// Hanya untuk tes di desktop: cargo run
fn main() -> eframe::Result {
    eframe::run_native(
        "Terra Launcher",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(terra_launcher::TerraApp::default()))),
    )
}
