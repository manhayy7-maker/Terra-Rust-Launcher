use eframe::egui::{self, Color32, RichText};

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Beranda,
    Versi,
    Pengaturan,
    Tentang,
}

pub struct TerraApp {
    tab: Tab,
}

impl Default for TerraApp {
    fn default() -> Self {
        Self { tab: Tab::Beranda }
    }
}

const UNGU: Color32 = Color32::from_rgb(139, 92, 246);
const LATAR: Color32 = Color32::from_rgb(15, 12, 26);

impl eframe::App for TerraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = LATAR;
        visuals.selection.bg_fill = UNGU;
        ctx.set_visuals(visuals);
        ctx.set_pixels_per_point(2.5);

        egui::TopBottomPanel::bottom("nav").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (t, nama) in [
                    (Tab::Beranda, "Beranda"),
                    (Tab::Versi, "Versi"),
                    (Tab::Pengaturan, "Pengaturan"),
                    (Tab::Tentang, "Tentang"),
                ] {
                    ui.selectable_value(&mut self.tab, t, nama);
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Beranda => {
                ui.add_space(24.0);
                ui.heading(RichText::new("Terra").color(UNGU).size(28.0));
                ui.label("Play Minecraft, Your Way.");
                ui.add_space(16.0);
                ui.add_enabled(false, egui::Button::new("Mulai Main"));
                ui.label("(belum terhubung ke JVM)");
            }
            Tab::Versi => {
                ui.heading("Versi");
                ui.label("Daftar versi akan muncul di sini.");
            }
            Tab::Pengaturan => {
                ui.heading("Pengaturan");
                ui.label("Belum ada pengaturan.");
            }
            Tab::Tentang => {
                ui.heading("Tentang");
                ui.label("Terra Launcher v0.1.0 (Rust + egui)");
            }
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    let mut options = eframe::NativeOptions::default();
    options.event_loop_builder = Some(Box::new(move |builder| {
        builder.with_android_app(app);
    }));

    eframe::run_native(
        "Terra Launcher",
        options,
        Box::new(|_cc| Ok(Box::new(TerraApp::default()))),
    )
    .unwrap();
}
