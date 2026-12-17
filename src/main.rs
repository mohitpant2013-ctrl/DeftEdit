slint::include_modules!();

use rfd::FileDialog;
use std::fs;
use std::path::{Path, PathBuf};

fn line_numbers(text: &str) -> String {
    let count = text.lines().count().max(1);
    (1..=count)
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn language_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "rs" => "Rust",
        "java" => "Java",
        "py" => "Python",
        "js" | "jsx" => "JavaScript",
        "ts" | "tsx" => "TypeScript",
        "c" | "h" => "C",
        "cpp" | "hpp" | "cc" => "C++",
        "cs" => "C#",
        "go" => "Go",
        "html" | "htm" => "HTML",
        "css" => "CSS",
        "json" => "JSON",
        "toml" => "TOML",
        "md" => "Markdown",
        "xml" => "XML",
        "yml" | "yaml" => "YAML",
        "sh" => "Shell",
        _ => "Plain Text",
    }
}

fn open_path(ui: &MainWindow, path: PathBuf) {
    match fs::read_to_string(&path) {
        Ok(contents) => {
            let display = path.to_string_lossy().to_string();
            ui.set_editor_text(contents.into());
            ui.set_file_path(display.clone().into());
            ui.set_recent_file(display.into());
            ui.set_language(language_for_path(&path).into());
            ui.set_is_dirty(false);
            ui.set_status(format!("Opened  •  {}", path.display()).into());
        }
        Err(error) => ui.set_status(format!("Open failed: {error}").into()),
    }
}

fn save_to_path(ui: &MainWindow, path: PathBuf) {
    let contents = ui.get_editor_text().to_string();
    match fs::write(&path, contents) {
        Ok(()) => {
            let display = path.to_string_lossy().to_string();
            ui.set_file_path(display.clone().into());
            ui.set_recent_file(display.clone().into());
            ui.set_language(language_for_path(&path).into());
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
        let Some(ui) = weak.upgrade() else {
            return;
        };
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
            open_path(&ui, path);
        }
    });

    let weak = window.as_weak();
    window.on_save_file(move || {
        let Some(ui) = weak.upgrade() else {
            return;
        };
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
        let Some(ui) = weak.upgrade() else {
            return;
        };
        if let Some(path) = FileDialog::new().set_title("Save file as").save_file() {
            save_to_path(&ui, path);
        }
    });

    let weak = window.as_weak();
    window.on_open_folder(move || {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        if let Some(folder) = FileDialog::new().set_title("Open folder").pick_folder() {
            let mut entries = match fs::read_dir(&folder) {
                Ok(items) => items.filter_map(Result::ok).collect::<Vec<_>>(),
                Err(error) => {
                    ui.set_status(format!("Folder error: {error}").into());
                    return;
                }
            };
            entries.sort_by_key(|entry| entry.file_name().to_string_lossy().to_lowercase());
            let listing = entries
                .iter()
                .map(|entry| {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if entry.path().is_dir() {
                        format!("▸ {name}/")
                    } else {
                        format!("  {name}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            ui.set_folder_path(folder.to_string_lossy().to_string().into());
            ui.set_folder_entries(listing.into());
            ui.set_show_sidebar(true);
            ui.set_status(format!("Folder opened  •  {}", folder.display()).into());
        }
    });

    let weak = window.as_weak();
    window.on_new_file(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_editor_text("".into());
            ui.set_file_path("".into());
            ui.set_language("Plain Text".into());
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
                "open-folder" => ui.invoke_open_folder(),
                "open-recent" => {
                    let recent = ui.get_recent_file().to_string();
                    if !recent.is_empty() {
                        open_path(&ui, PathBuf::from(recent));
                    } else {
                        ui.set_status("No recent file in this session.".into());
                    }
                }
                "toggle-sidebar" => ui.set_show_sidebar(!ui.get_show_sidebar()),
                "toggle-line-numbers" => {
                    ui.set_show_line_numbers(!ui.get_show_line_numbers())
                }
                "close-file" => {
                    ui.set_editor_text("".into());
                    ui.set_file_path("".into());
                    ui.set_language("Plain Text".into());
                    ui.set_is_dirty(false);
                    ui.set_status("File closed".into());
                }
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
