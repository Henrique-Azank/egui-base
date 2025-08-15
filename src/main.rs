
// Third-party dependencies
use eframe::egui;

/**
 * Main entrypoint for the application
 */
fn main() {
    // Set up the native options for the application
    let options = eframe::NativeOptions::default();

    // Run the native eframe application
    eframe::run_native(
        "egui-base",
        options,
        Box::new(|_cc| Box::new(MyApp::default())),
    )
    .unwrap();
}

/**
 * Application state struct
 * - Instantiate a counter
 */
#[derive(Default)]
struct MyApp {
    counter: u32,
}

/**
 * Implement the eframe::App trait for MyApp struct
 */
impl eframe::App for MyApp {

    // Main method implementation
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {

            // UI elements
            ui.heading("Hello from eframe / egui!");
            ui.horizontal(|ui| {
                if ui.button("+1").clicked() {
                    self.counter = self.counter.wrapping_add(1);
                }
                if ui.button("-1").clicked() {
                    self.counter = self.counter.wrapping_sub(1);
                }
                ui.label(format!("Counter: {}", self.counter));
            });
            ui.add_space(8.0);
            ui.label("This is a minimal native eframe application.");

        });
    }

}
