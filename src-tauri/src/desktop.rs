use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    App, AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Window, WindowEvent,
};

const MIN_WIDTH: u32 = 760;
const MIN_HEIGHT: u32 = 560;

#[derive(Clone, Copy, Serialize, Deserialize)]
struct WindowGeometry {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

static GEOMETRY: OnceLock<Mutex<Option<WindowGeometry>>> = OnceLock::new();

fn geometry_cell() -> &'static Mutex<Option<WindowGeometry>> {
    GEOMETRY.get_or_init(|| Mutex::new(None))
}

fn state_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("window-state.json"))
}

fn read_geometry(window: &Window) -> Option<WindowGeometry> {
    let position = window.outer_position().ok()?;
    let size = window.inner_size().ok()?;
    Some(WindowGeometry {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    })
}

fn restore_window(app: &App, geometry: WindowGeometry) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if geometry.width >= MIN_WIDTH && geometry.height >= MIN_HEIGHT {
        let _ = window.set_size(PhysicalSize::new(geometry.width, geometry.height));
    }
    let visible = window
        .available_monitors()
        .map(|monitors| {
            monitors.iter().any(|monitor| {
                let origin = monitor.position();
                let size = monitor.size();
                let right = geometry.x + geometry.width as i32;
                let bottom = geometry.y + geometry.height as i32;
                let monitor_right = origin.x + size.width as i32;
                let monitor_bottom = origin.y + size.height as i32;
                right > origin.x
                    && geometry.x < monitor_right
                    && bottom > origin.y
                    && geometry.y < monitor_bottom
            })
        })
        .unwrap_or(false);
    if visible {
        let _ = window.set_position(PhysicalPosition::new(geometry.x, geometry.y));
    }
}

fn capture_geometry(window: &Window) {
    if let Some(geometry) = read_geometry(window) {
        if let Ok(mut guard) = geometry_cell().lock() {
            *guard = Some(geometry);
        }
    }
}

pub fn save_window_state(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Ok(geometry) = window
            .outer_position()
            .and_then(|position| window.inner_size().map(|size| (position, size)))
            .map(|(position, size)| WindowGeometry {
                x: position.x,
                y: position.y,
                width: size.width,
                height: size.height,
            })
        {
            if let Ok(mut guard) = geometry_cell().lock() {
                *guard = Some(geometry);
            }
        }
    }
    let Some(path) = state_path(app) else {
        return;
    };
    let geometry = geometry_cell().lock().ok().and_then(|guard| *guard);
    let Some(geometry) = geometry else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(&geometry) {
        let _ = fs::write(path, json);
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn setup_menu(app: &mut App) -> tauri::Result<()> {
    let new_post = MenuItem::with_id(app, "new-post", "New post", true, Some("CmdOrCtrl+N"))?;
    let refresh = MenuItem::with_id(
        app,
        "refresh",
        "Refresh timelines",
        true,
        Some("CmdOrCtrl+R"),
    )?;
    let shortcuts = MenuItem::with_id(
        app,
        "shortcuts",
        "Keyboard shortcuts",
        true,
        Some("CmdOrCtrl+/"),
    )?;
    let appearance = MenuItem::with_id(app, "appearance", "Appearance", true, Some("CmdOrCtrl+,"))?;
    let show = MenuItem::with_id(app, "show-window", "Show Urara", true, None::<&str>)?;

    let app_menu = Submenu::with_items(
        app,
        "Urara",
        true,
        &[
            &PredefinedMenuItem::about(app, None, None)?,
            &PredefinedMenuItem::separator(app)?,
            &new_post,
            &refresh,
            &shortcuts,
            &appearance,
            &PredefinedMenuItem::separator(app)?,
            &show,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;
    let edit_menu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let window_menu = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &PredefinedMenuItem::fullscreen(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    let menu = Menu::with_items(app, &[&app_menu, &edit_menu, &window_menu])?;
    app.set_menu(menu)?;

    app.on_menu_event(|app, event| match event.id().as_ref() {
        "new-post" => {
            let _ = app.emit("menu://compose", ());
        }
        "refresh" => {
            let _ = app.emit("menu://refresh", ());
        }
        "shortcuts" => {
            let _ = app.emit("menu://shortcuts", ());
        }
        "appearance" => {
            let _ = app.emit("menu://appearance", ());
        }
        "show-window" => show_main_window(app),
        _ => {}
    });
    Ok(())
}

fn setup_tray(app: &mut App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "tray-show", "Show Urara", true, None::<&str>)?;
    let new_post = MenuItem::with_id(app, "tray-new-post", "New post", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &show,
            &new_post,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;
    let Some(icon) = app.default_window_icon().cloned() else {
        return Ok(());
    };
    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .tooltip("Urara")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray-show" => show_main_window(app),
            "tray-new-post" => {
                show_main_window(app);
                let _ = app.emit("menu://compose", ());
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                show_main_window(app);
            }
        })
        .build(app)?;
    Ok(())
}

pub fn init(app: &mut App) -> tauri::Result<()> {
    let saved = state_path(app.app_handle()).and_then(|path| {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<WindowGeometry>(&text).ok())
    });
    if let Some(geometry) = saved {
        if let Ok(mut guard) = geometry_cell().lock() {
            *guard = Some(geometry);
        }
        restore_window(app, geometry);
    }
    setup_menu(app)?;
    setup_tray(app)?;
    Ok(())
}

pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    match event {
        WindowEvent::Moved(_)
        | WindowEvent::Resized(_)
        | WindowEvent::ScaleFactorChanged { .. } => {
            capture_geometry(window);
        }
        WindowEvent::CloseRequested { api, .. } => {
            save_window_state(window.app_handle());
            api.prevent_close();
            let _ = window.hide();
        }
        WindowEvent::Destroyed => {
            save_window_state(window.app_handle());
        }
        _ => {}
    }
}
