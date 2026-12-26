// Esconde o console no build de release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod commands;
mod dupes;
mod history;
mod programs;
mod rules;
mod safety;
mod scan;
mod trasher;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::places::places,
            commands::programs::installed,
            commands::scan::scan,
            commands::scan::cancel,
            commands::explore::children,
            commands::analyze::overview,
            commands::analyze::largest,
            commands::analyze::junk,
            commands::analyze::forgotten,
            commands::analyze::duplicates,
            commands::actions::move_to_trash,
            commands::actions::reveal,
            commands::actions::open_folder,
            commands::history::history,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o DiskBlitz");
}
