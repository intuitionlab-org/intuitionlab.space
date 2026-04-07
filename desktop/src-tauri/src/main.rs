#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .setup(|_app| {
            log::info!("IntuitionLab desktop shell started, pointing to shared web runtime");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run Tauri application");
}
