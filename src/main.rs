mod app;


use eframe::NativeOptions;


fn main() -> eframe::Result<()> {
    
    let native_options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
                      .with_inner_size(egui::Vec2::new(400.0, 300.0))
                      .with_min_inner_size(egui::Vec2::new(360.0, 240.0)),
        ..Default::default()
    };

    eframe::run_native(
        "PassGen GUI", 
        native_options, 
        Box::new(|cc| Ok(Box::new(app::PassgenApp::new(cc)))),
    )
}
