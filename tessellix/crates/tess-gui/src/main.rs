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
            // 12-tab browse table before the first frame (the old
            // synchronous `new()` burned ≈ 40.5 CPU-s — of which
            // ≈ 36.4 was that table — before the window even mapped).
            // The tab table lands on a worker thread and the Browse
            // surface draws a placeholder band until it does; card
            // previews fill progressively on the worker pool. The test
            // path keeps `new()` (synchronous, full registry up front).
            Ok(Box::new(ui::GuiApp::new_lazy(&cc.egui_ctx)))
        }),
    )
}
