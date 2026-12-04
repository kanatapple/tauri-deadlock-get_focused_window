// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use std::time::Duration;
use tauri::Manager;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                // wait until the event loop is running
                std::thread::sleep(Duration::from_secs(2));
                let h = handle.clone();
                handle
                    .run_on_main_thread(move || {
                        let bg = h.clone();
                        std::thread::spawn(move || {
                            eprintln!("bg: calling get_focused_window()");
                            let _ = bg.get_focused_window(); // holds windows lock, waits for main thread
                            eprintln!("bg: returned"); // never printed
                        });
                        std::thread::sleep(Duration::from_millis(500));
                        eprintln!("main: calling windows()");
                        let _ = h.windows(); // blocks on the windows lock forever
                        eprintln!("main: returned"); // never printed
                    })
                    .unwrap();
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
