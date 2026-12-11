//! tessellix GUI (egui/eframe).

mod ui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 640.0])
            .with_title("tessellix"),
        ..Default::default()
    };
    eframe::run_native(
        "tessellix",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            // F1 (async first paint): `new_lazy` does NOT build the
            // eager full registry OR the 12-tab browse table before the
            // first frame (the old synchronous path paid both — the
            // release battery measured the registry build as ~37 s and
            // the tab table as tens of CPU-seconds — before the window
            // even mapped). `new_lazy` seeds the App with one square
            // card; the worker thread builds the registry + tab table
            // and hands them over, and the Browse surface draws a
            // placeholder band until they land. Card previews then fill
            // progressively on the worker pool (registries cloned, not
            // rebuilt). The test path keeps `new()` (synchronous, full
            // registry up front).
            Ok(Box::new(ui::GuiApp::new_lazy(&cc.egui_ctx)))
        }),
    )
}
