#![cfg(target_os = "android")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use vectorcraft_engine::Session;
use vectorcraft_ui_egui::{Services, VectorcraftApp};
use winit::platform::android::activity::AndroidApp;

use eframe::egui;

struct Workstation(VectorcraftApp);

impl eframe::App for Workstation {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.0.logic(ctx);
        self.0.finish_ime_logic(ctx);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.0.raw_input_hook(ctx, input);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ui(ui);
    }
}

// android-activity calls this Rust symbol from the NativeActivity thread.
#[allow(unsafe_code, reason = "android-activity requires an unmangled entry symbol")]
#[unsafe(no_mangle)]
fn android_main(activity: AndroidApp) {
    let data_dir = activity.internal_data_path();
    let options = eframe::NativeOptions { android_app: Some(activity), ..Default::default() };

    let result = eframe::run_native(
        "VectorCraft",
        options,
        Box::new(move |cc| {
            VectorcraftApp::install_ime_reset_hooks(&cc.egui_ctx);
            let mut session = Session::new();
            session.recovery.set_default_folder(data_dir.as_ref().map(|dir| dir.join("Data Recovery").to_string_lossy().into_owned()));
            Ok(Box::new(Workstation(VectorcraftApp::new(session, Services::default()))))
        }),
    );

    if let Err(error) = result {
        log::error!("VectorCraft Android startup failed: {error}");
    }
}
