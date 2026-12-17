slint::include_modules!();

use rfd::FileDialog;
use std::fs;
use std::path::PathBuf;

fn line_numbers(text: &str) -> String {
    let count = text.lines().count().max(1);
    (1..=count)
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\\n")
}

fn save_to_path(ui: &MainWindow, path: PathBuf) {
    let contents = ui.get_editor_text().to_string();
    match fs::write(&path, contents) {
        Ok(()) => {
            let display = path.to_string_lossy().to_string();
            ui.set_file_path(display.clone().into());
            ui.set_is_dirty(false);
            ui.set_status(format!("Saved  •  {display}").into());
        }
        Err(error) => ui.set_status(format!("Save failed: {error}").into()),
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;

    let weak = window.as_weak();
    window.on_update_line_numbers(move |text| {
        if let Some(ui) = weak.upgrade() {
            ui.set_line_number_text(line_numbers(&text).into());
        }
    });

    let weak = window.as_weak();
    window.on_open_file(move || {
        let Some(ui) = weak.upgrade() else { return };
        if let Some(path) = FileDialog::new()
            .set_title("Open file")
            .add_filter(
                "Text and source files",
                &[
                    "txt", "md", "rs", "toml", "json", "yaml", "yml", "py", "java", "js", "ts",
                    "html", "css", "c", "h", "cpp", "hpp", "cs", "go", "xml", "ini", "bat", "sh",
                ],
            )
            .pick_file()
        {
            match fs::read_to_string(&path) {
                Ok(contents) => {
                    ui.set_editor_text(contents.into());
                    ui.set_file_path(path.to_string_lossy().to_string().into());
                    ui.set_is_dirty(false);
                    ui.set_status(format!("Opened  •  {}", path.display()).into());
                }
                Err(error) => ui.set_status(format!("Open failed: {error}").into()),
            }
        }
    });

    let weak = window.as_weak();
    window.on_save_file(move || {
        let Some(ui) = weak.upgrade() else { return };
        let current = ui.get_file_path().to_string();
        if current.trim().is_empty() {
            if let Some(path) = FileDialog::new().set_title("Save file as").save_file() {
                save_to_path(&ui, path);
            }
        } else {
            save_to_path(&ui, PathBuf::from(current));
        }
    });

    let weak = window.as_weak();
    window.on_save_as(move || {
        let Some(ui) = weak.upgrade() else { return };
        if let Some(path) = FileDialog::new().set_title("Save file as").save_file() {
            save_to_path(&ui, path);
        }
    });

    let weak = window.as_weak();
    window.on_new_file(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_editor_text("".into());
            ui.set_file_path("".into());
            ui.set_is_dirty(false);
            ui.set_status("New file  •  Unsaved".into());
        }
    });

    let weak = window.as_weak();
    window.on_menu_action(move |action| {
        if let Some(ui) = weak.upgrade() {
            ui.set_open_menu("".into());
            match action.as_str() {
                "new" => ui.invoke_new_file(),
                "open" => ui.invoke_open_file(),
                "save" => ui.invoke_save_file(),
                "save-as" => ui.invoke_save_as(),
                "undo" => ui.set_status("Undo is available from the editor context menu.".into()),
                "redo" => ui.set_status("Redo is available from the editor context menu.".into()),
                "find" => ui.set_show_find(true),
                "replace" => ui.set_show_replace(true),
                "toggle-wrap" => {
                    let next = !ui.get_word_wrap();
                    ui.set_word_wrap(next);
                    ui.set_status(if next {
                        "Word wrap enabled".into()
                    } else {
                        "Word wrap disabled".into()
                    });
                }
                "zoom-in" => ui.set_font_size((ui.get_font_size() + 1.0).min(28.0)),
                "zoom-out" => ui.set_font_size((ui.get_font_size() - 1.0).max(9.0)),
                "close-menu" => {}
                _ => {
                    ui.set_status(format!("{} is planned for the next editor pass", action).into())
                }
            }
        }
    });

    window.run()
}
