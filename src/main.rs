fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 820.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Fenergrasm",
        options,
        Box::new(|cc| Ok(Box::new(fenergrasm::App::new(cc)))),
    )
}
