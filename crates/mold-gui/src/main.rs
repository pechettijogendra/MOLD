//! mold-gui binary entry point.
//! Launches the spatial desktop workspace with eframe (egui).

fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        "Mold — Running software as a live material",
        options,
        Box::new(|_cc| {
            let host: Box<dyn mold_host::Introspector + Send> =
                Box::new(mold_host::FakeAdapter::new());
            Ok(Box::new(mold_gui::MoldGui::new(host)))
        }),
    );
}
