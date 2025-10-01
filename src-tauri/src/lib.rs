// src-tauri/src/lib.rs
use tauri::Manager;

pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      // macOS: accessory/background app (no Dock icon)
      #[cfg(target_os = "macos")]
      {
        app.set_activation_policy(tauri::ActivationPolicy::Accessory);
      }

      // --- Global shortcut plugin + registration ---
      #[cfg(desktop)]
      {
        use tauri_plugin_global_shortcut::{
          Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState, Builder as GsBuilder
        };

        // Install the plugin with a handler
        app.handle().plugin(
          GsBuilder::new()
            .with_handler(move |app, shortcut, event| {
              if event.state() == ShortcutState::Pressed {
                if let Some(win) = app.get_webview_window("main") {
                  tauri::async_runtime::spawn(async move {
                    let _ = if win.is_visible().unwrap_or(false) {
                      win.hide()
                    } else {
                      win.show().and_then(|_| win.set_focus())
                    };
                    #[cfg(not(target_os = "macos"))]
                    { let _ = win.set_skip_taskbar(!win.is_visible().unwrap_or(true)); }
                  });
                }
              }
            })
            .build()
        )?;

        // REGISTER Cmd/Ctrl+K (must be done explicitly)
        #[cfg(target_os = "macos")]
        let combo = Shortcut::new(Some(Modifiers::SUPER), Code::KeyK);    // Cmd+K on macOS
        #[cfg(not(target_os = "macos"))]
        let combo = Shortcut::new(Some(Modifiers::CONTROL), Code::KeyK);  // Ctrl+K on Win/Linux

        app.global_shortcut().register(combo)?;
      }

      // Optional initial taskbar state
      #[cfg(not(target_os = "macos"))]
      if let Some(main) = app.get_webview_window("main") {
        let _ = main.set_skip_taskbar(false);
      }

      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri");
}
