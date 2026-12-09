#![windows_subsystem = "windows"]

mod admin;
mod app;
mod backend;
mod cleanup;
mod debloat;
mod demo;
mod drivers;
mod eco_mode;
mod game_mode;
mod games;
mod i18n;
mod steam;
mod storage;
mod system;
mod theme;
mod watcher;
mod xml;

use std::sync::Arc;

use eframe::egui;

use crate::backend::{Backend, Windows};
use crate::demo::Demo;

const APP_NAME: &str = "Clutch";

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let (backend, demo): (Arc<dyn Backend>, bool) = match args.get(1).map(String::as_str) {
        Some(admin::ARG) => std::process::exit(admin::run(&args)),
        Some(watcher::ARG) => std::process::exit(watcher::run()),
        Some(demo::ARG) => {
            demo::prepare_storage().expect("could not prepare the demo data folder");
            (Arc::new(Demo::new()), true)
        }
        _ => {
            storage::migrate_legacy_data();
            (Arc::new(Windows), false)
        }
    };
    let title = match demo {
        true => format!("{APP_NAME} (demo)"),
        false => APP_NAME.to_string(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(&title)
            .with_inner_size([1080.0, 720.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_decorations(false)
            .with_icon(Arc::new(theme::icon())),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(APP_NAME, options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, backend, demo)))))
}
