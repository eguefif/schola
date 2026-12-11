mod phoenix;

use std::sync::Arc;

use phoenix::PhoenixServer;
use tauri::{Manager, RunEvent, Url};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let server = Arc::new(PhoenixServer::start(&handle)?);
            app.manage(server.clone());

            // Show the loading page until Phoenix answers, then switch to it.
            std::thread::spawn(move || {
                let Some(window) = handle.get_webview_window("main") else {
                    return;
                };
                match server.wait_until_ready() {
                    Ok(()) => {
                        let url = Url::parse(&server.url()).unwrap();
                        if let Err(e) = window.navigate(url) {
                            eprintln!("could not open Phoenix: {e}");
                        }
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        let msg = serde_json::to_string(&e).unwrap();
                        let _ = window.eval(format!("window.showError({msg})"));
                    }
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|handle, event| {
        if let RunEvent::Exit = event {
            if let Some(server) = handle.try_state::<Arc<PhoenixServer>>() {
                server.stop();
            }
        }
    });
}
