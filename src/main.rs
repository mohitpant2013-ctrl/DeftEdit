slint::include_modules!();

use std::fs;
use std::path::Path;

fn line_numbers(text: &str) -> String {
    let count = text.lines().count().max(1);
    (1..=count)
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\\n")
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

        let path = ui.get_file_path().to_string();
        if path.trim().is_empty() {
            ui.set_status("Enter a file path first.".into());
            return;
        }

        match fs::read_to_string(&path) {
            Ok(contents) => {
                ui.set_editor_text(contents.into());
                ui.set_status(format!("Opened: {path}").into());
            }
            Err(error) => {
                ui.set_status(format!("Could not open file: {error}").into());
            }
        }
    });

    let weak = window.as_weak();
    window.on_save_file(move || {
        let Some(ui) = weak.upgrade() else {
            return;
        };

        let path = ui.get_file_path().to_string();
        if path.trim().is_empty() {
            ui.set_status("Enter a file path first.".into());
            return;
        }

        let contents = ui.get_editor_text().to_string();
        match fs::write(Path::new(&path), contents) {
            Ok(()) => ui.set_status(format!("Saved: {path}").into()),
            Err(error) => {
                ui.set_status(format!("Could not save file: {error}").into());
            }
        }
    });

    window.run()
}
