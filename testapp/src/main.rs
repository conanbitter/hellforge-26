#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod pixanv;

fn main() {
    let config = pixanv::AppConfig {
        initial_scale: 3,
        title: String::from("Test App"),
        ..Default::default()
    };

    pixanv::AppWindow::run(config);
}
