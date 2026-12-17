mod editor_tools;
mod extra_features;
mod snippets;
mod language_support;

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
    crate::language_support::language_for_path(path)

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


fn transform_text(text: &str, action: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let result = match action {
        "trim-trailing" => lines.iter().map(|line| line.trim_end()).collect::<Vec<_>>().join("\n"),
        "trim-leading" => lines.iter().map(|line| line.trim_start()).collect::<Vec<_>>().join("\n"),
        "trim-document" => text.trim().to_string(),
        "remove-blank" => lines.iter().filter(|line| !line.trim().is_empty()).copied().collect::<Vec<_>>().join("\n"),
        "collapse-blank" => {
            let mut out = Vec::new(); let mut blank = false;
            for line in &lines { let now = line.trim().is_empty(); if !(now && blank) { out.push(*line); } blank = now; }
            out.join("\n")
        },
        "remove-duplicates" => {
            let mut seen = std::collections::HashSet::new();
            lines.iter().filter(|line| seen.insert(**line)).copied().collect::<Vec<_>>().join("\n")
        },
        "sort-lines" => { let mut v=lines.clone(); v.sort(); v.join("\n") },
        "sort-desc" => { let mut v=lines.clone(); v.sort_by(|a,b| b.cmp(a)); v.join("\n") },
        "sort-insensitive" => { let mut v=lines.clone(); v.sort_by_key(|s| s.to_lowercase()); v.join("\n") },
        "reverse-lines" => { let mut v=lines.clone(); v.reverse(); v.join("\n") },
        "uppercase" => text.to_uppercase(),
        "lowercase" => text.to_lowercase(),
        "toggle-case" => text.chars().map(|c| if c.is_lowercase(){c.to_uppercase().to_string()}else{c.to_lowercase().to_string()}).collect(),
        "tabs-spaces" => text.replace("\t", "    "),
        "spaces-tabs" => text.replace("    ", "\t"),
        "indent-all" => lines.iter().map(|line| format!("    {line}")).collect::<Vec<_>>().join("\n"),
        "unindent-all" => lines.iter().map(|line| line.strip_prefix("    ").unwrap_or(line).strip_prefix('\t').unwrap_or(line.strip_prefix("    ").unwrap_or(line))).collect::<Vec<_>>().join("\n"),
        "join-lines" => lines.iter().map(|s| s.trim()).collect::<Vec<_>>().join(" "),
        "add-final-newline" => { let mut s=text.to_string(); if !s.is_empty() && !s.ends_with('\n') { s.push('\n'); } s },
        "remove-final-newline" => text.trim_end_matches(['\r','\n']).to_string(),
        "duplicate-document" => format!("{text}\n{text}"),
        "number-lines" => lines.iter().enumerate().map(|(i,line)| format!("{:>4}  {}",i+1,line)).collect::<Vec<_>>().join("\n"),
        "remove-trailing-blank" => text.trim_end_matches(|c| c=='\n' || c=='\r').to_string(),
        "ensure-final-blank" => format!("{}\n\n",text.trim_end_matches(['\r','\n'])),
        "dedupe-sort" => { let mut v=lines.clone(); v.sort(); v.dedup(); v.join("\n") },
        "capitalize-lines" => lines.iter().map(|line| {
            let mut chars = line.chars();
            match chars.next() { Some(first) => first.to_uppercase().to_string() + chars.as_str(), None => String::new() }
        }).collect::<Vec<_>>().join("\n"),
        "reverse-each-line" => lines.iter().map(|line| line.chars().rev().collect::<String>()).collect::<Vec<_>>().join("\n"),
        "duplicate-each-line" => lines.iter().flat_map(|line| [*line, *line]).collect::<Vec<_>>().join("\n"),
        "bullet-lines" => lines.iter().map(|line| format!("• {line}")).collect::<Vec<_>>().join("\n"),
        "dash-lines" => lines.iter().map(|line| format!("- {line}")).collect::<Vec<_>>().join("\n"),
        "number-lines-zero" => lines.iter().enumerate().map(|(i, line)| format!("{i}: {line}")).collect::<Vec<_>>().join("\n"),
        "rotate-lines-up" => { let mut v=lines.clone(); if v.len()>1 { v.rotate_left(1); } v.join("\n") },
        "rotate-lines-down" => { let mut v=lines.clone(); if v.len()>1 { v.rotate_right(1); } v.join("\n") },
        "blank-between" => lines.join("\n\n"),
        "remove-non-ascii" => text.chars().filter(char::is_ascii).collect(),
        "remove-digits" => text.chars().filter(|c| !c.is_ascii_digit()).collect(),
        "remove-punctuation" => text.chars().filter(|c| !c.is_ascii_punctuation()).collect(),
        "remove-leading-empty" => lines.iter().skip_while(|line| line.trim().is_empty()).copied().collect::<Vec<_>>().join("\n"),
        "remove-trailing-empty" => lines.iter().rev().skip_while(|line| line.trim().is_empty()).copied().collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"),
        "collapse-spaces" => lines.iter().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n"),
        "normalize-lf" => text.replace("\r\n", "\n").replace('\r', "\n"),
        "normalize-crlf" => text.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\r\n"),
        "remove-bom" => text.strip_prefix('\u{feff}').unwrap_or(text).to_string(),
        "add-bom" => if text.starts_with('\u{feff}') { text.to_string() } else { format!("\u{feff}{text}") },
        "tabs-2" => text.replace('\t', "  "),
        "tabs-8" => text.replace('\t', "        "),
        "spaces-2-tabs" => text.replace("  ", "\t"),
        "collapse-horizontal" => lines.iter().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n"),
        "wrap-80" => wrap_text(text, 80),
        "wrap-100" => wrap_text(text, 100),
        "unwrap-paragraphs" => text.split("\n\n").map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n\n"),
        "indent-2" => lines.iter().map(|line| format!("  {line}")).collect::<Vec<_>>().join("\n"),
        "indent-8" => lines.iter().map(|line| format!("        {line}")).collect::<Vec<_>>().join("\n"),
        "remove-indent" => lines.iter().map(|line| line.trim_start()).collect::<Vec<_>>().join("\n"),
        "remove-common-indent" => {
            let width = lines.iter().filter(|line| !line.trim().is_empty()).map(|line| line.len() - line.trim_start().len()).min().unwrap_or(0);
            lines.iter().map(|line| if line.len() >= width { &line[width..] } else { line }).collect::<Vec<_>>().join("\n")
        },
        "prefix-comment" => lines.iter().map(|line| format!("// {line}")).collect::<Vec<_>>().join("\n"),
        "prefix-quote" => lines.iter().map(|line| format!("> {line}")).collect::<Vec<_>>().join("\n"),
        "strip-html-tags" => {
            let mut out = String::new(); let mut inside = false;
            for ch in text.chars() { match ch { '<' => inside = true, '>' => inside = false, _ if !inside => out.push(ch), _ => {} } }
            out
        },
        "html-escape" => text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;"),
        "html-unescape" => text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&"),
        "title-case" => title_case(text),
        "sentence-case" => sentence_case(text),
        "snake-case" => word_case(text, "_", false, false),
        "kebab-case" => word_case(text, "-", false, false),
        "camel-case" => word_case(text, "", true, false),
        "pascal-case" => word_case(text, "", true, true),
        "constant-case" => word_case(text, "_", false, true),
        "sort-by-length" => { let mut v=lines.clone(); v.sort_by_key(|line| line.chars().count()); v.join("\n") },
        "reverse-words" => text.split_whitespace().rev().collect::<Vec<_>>().join(" "),
        "sort-words" => { let mut v=text.split_whitespace().collect::<Vec<_>>(); v.sort_by_key(|w| w.to_lowercase()); v.join(" ") },
        "unique-words" => { let mut seen=std::collections::HashSet::new(); text.split_whitespace().filter(|w| seen.insert(w.to_lowercase())).collect::<Vec<_>>().join(" ") },
        "duplicate-first-line" => lines.first().map(|line| format!("{line}\n{text}")).unwrap_or_default(),
        "duplicate-last-line" => lines.last().map(|line| format!("{text}\n{line}")).unwrap_or_default(),
        "remove-first-line" => lines.iter().skip(1).copied().collect::<Vec<_>>().join("\n"),
        "remove-last-line" => lines.iter().take(lines.len().saturating_sub(1)).copied().collect::<Vec<_>>().join("\n"),
        "swap-line-pairs" => { let mut v=lines.clone(); for pair in v.chunks_mut(2) { if pair.len()==2 { pair.swap(0,1); } } v.join("\n") },
        "tabs-1" => text.replace('\t', " "),
        "tabs-3" => text.replace('\t', "   "),
        "remove-all-whitespace" => text.chars().filter(|c| !c.is_whitespace()).collect(),
        "spaces-underscores" => text.replace(' ', "_"),
        "underscores-spaces" => text.replace('_', " "),
        "hyphens-spaces" => text.replace('-', " "),
        "spaces-hyphens" => text.split_whitespace().collect::<Vec<_>>().join("-"),
        "strip-quotes" => lines.iter().map(|line| line.trim_matches(|c| c == '\'' || c == '"')).collect::<Vec<_>>().join("\n"),
        "wrap-quotes" => lines.iter().map(|line| format!("\"{line}\"")).collect::<Vec<_>>().join("\n"),
        "prefix-hash" => lines.iter().map(|line| format!("# {line}")).collect::<Vec<_>>().join("\n"),
        "prefix-star" => lines.iter().map(|line| format!("* {line}")).collect::<Vec<_>>().join("\n"),
        "suffix-semicolon" => lines.iter().map(|line| if line.trim().is_empty(){line.to_string()}else{format!("{line};")}).collect::<Vec<_>>().join("\n"),
        "suffix-comma" => lines.iter().map(|line| if line.trim().is_empty(){line.to_string()}else{format!("{line},")}).collect::<Vec<_>>().join("\n"),
        "remove-parentheses" => text.chars().filter(|c| *c!='(' && *c!=')').collect(),
        "remove-brackets" => text.chars().filter(|c| *c!='[' && *c!=']').collect(),
        "remove-braces" => text.chars().filter(|c| *c!='{' && *c!='}').collect(),
        "normalize-nbsp" => text.replace('\u{00a0}', " "),
        _ => return crate::editor_tools::transform(text, action).or_else(|| crate::extra_features::transform(text, action)),
    };
    Some(result)
}

fn wrap_text(text: &str, width: usize) -> String {
    text.split('\n').map(|line| {
        let mut out = String::new();
        let mut column = 0usize;
        for word in line.split_whitespace() {
            let extra = if column == 0 { word.len() } else { word.len() + 1 };
            if column > 0 && column + extra > width {
                out.push('\n');
                out.push_str(word);
                column = word.len();
            } else {
                if column > 0 { out.push(' '); }
                out.push_str(word);
                column += extra;
            }
        }
        out
    }).collect::<Vec<_>>().join("\n")
}


fn title_case(text: &str) -> String {
    text.split_whitespace().map(|word| {
        let mut chars = word.chars();
        chars.next().map(|first| first.to_uppercase().to_string() + &chars.as_str().to_lowercase()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ")
}

fn sentence_case(text: &str) -> String {
    let mut output = String::new();
    let mut capitalize = true;
    for ch in text.chars() {
        if capitalize && ch.is_alphabetic() {
            output.extend(ch.to_uppercase());
            capitalize = false;
        } else {
            output.extend(ch.to_lowercase());
        }
        if matches!(ch, '.' | '!' | '?') { capitalize = true; }
    }
    output
}

fn word_case(text: &str, separator: &str, camel: bool, upper_first: bool) -> String {
    let words = text.split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>();
    let mut output = String::new();
    for (index, word) in words.iter().enumerate() {
        if camel {
            if index == 0 && !upper_first {
                output.push_str(word);
            } else {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    output.extend(first.to_uppercase());
                    output.push_str(chars.as_str());
                }
            }
        } else if upper_first {
            output.push_str(&word.to_uppercase());
        } else {
            output.push_str(word);
        }
        if !camel && index + 1 < words.len() { output.push_str(separator); }
    }
    output
}

fn completion_prefix(text: &str) -> String {
    text.chars().rev().take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_').collect::<String>().chars().rev().collect()
}

fn completion_list(language: &str, text: &str) -> String {
    let prefix = completion_prefix(text);
    if prefix.len() < 2 { return String::new(); }
    crate::language_support::completion_candidates(language, &prefix).join("\n")
}

fn count_words(text: &str) -> usize { text.split_whitespace().count() }
fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;

    let weak = window.as_weak();
    window.on_request_completions(move |text| {
        if let Some(ui) = weak.upgrade() {
            let suggestions = completion_list(&ui.get_language().to_string(), &text);
            ui.set_completion_visible(!suggestions.is_empty());
            ui.set_completion_suggestions(suggestions.into());
        }
    });

    let weak = window.as_weak();
    window.on_accept_completion(move || {
        if let Some(ui) = weak.upgrade() {
            let suggestions = ui.get_completion_suggestions().to_string();
            if let Some(candidate) = suggestions.lines().next() {
                let current = ui.get_editor_text().to_string();
                let prefix = completion_prefix(&current);
                if !prefix.is_empty() && candidate.starts_with(&prefix) {
                    let updated = format!("{}{}", &current[..current.len() - prefix.len()], candidate);
                    ui.set_editor_text(updated.into());
                    ui.set_is_dirty(true);
                    ui.set_status(format!("Completed: {candidate}").into());
                }
            }
            ui.set_completion_visible(false);
            ui.set_completion_suggestions("".into());
        }
    });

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
                "toggle-line-numbers" => ui.set_show_line_numbers(!ui.get_show_line_numbers()),
                "transform:trim-trailing" | "transform:trim-leading" | "transform:trim-document"
                | "transform:remove-blank" | "transform:collapse-blank" | "transform:remove-duplicates"
                | "transform:sort-lines" | "transform:sort-desc" | "transform:sort-insensitive"
                | "transform:reverse-lines" | "transform:uppercase" | "transform:lowercase"
                | "transform:toggle-case" | "transform:tabs-spaces" | "transform:spaces-tabs"
                | "transform:indent-all" | "transform:unindent-all" | "transform:join-lines"
                | "transform:add-final-newline" | "transform:remove-final-newline"
                | "transform:duplicate-document" | "transform:number-lines"
                | "transform:remove-trailing-blank" | "transform:ensure-final-blank"
                | "transform:dedupe-sort" | "transform:capitalize-lines" | "transform:reverse-each-line"
                | "transform:duplicate-each-line" | "transform:bullet-lines" | "transform:dash-lines"
                | "transform:number-lines-zero" | "transform:rotate-lines-up" | "transform:rotate-lines-down"
                | "transform:blank-between" | "transform:remove-non-ascii" | "transform:remove-digits"
                | "transform:remove-punctuation" | "transform:remove-leading-empty"
                | "transform:remove-trailing-empty" | "transform:collapse-spaces" => {
                    let key = action.strip_prefix("transform:").unwrap_or("");
                    if let Some(updated) = transform_text(&ui.get_editor_text().to_string(), key) {
                        ui.set_editor_text(updated.into());
                        ui.set_is_dirty(true);
                        ui.set_status(format!("Applied format: {key}").into());
                    }
                }
                "transform:normalize-lf" | "transform:normalize-crlf" | "transform:remove-bom"
                | "transform:add-bom" | "transform:tabs-2" | "transform:tabs-8"
                | "transform:spaces-2-tabs" | "transform:collapse-horizontal"
                | "transform:wrap-80" | "transform:wrap-100" | "transform:unwrap-paragraphs"
                | "transform:indent-2" | "transform:indent-8" | "transform:remove-indent"
                | "transform:remove-common-indent" | "transform:prefix-comment"
                | "transform:prefix-quote" | "transform:strip-html-tags"
                | "transform:html-escape" | "transform:html-unescape" => {
                    let key = action.strip_prefix("transform:").unwrap_or("");
                    if let Some(updated) = transform_text(&ui.get_editor_text().to_string(), key) {
                        ui.set_editor_text(updated.into());
                        ui.set_is_dirty(true);
                        ui.set_status(format!("Applied text operation: {key}").into());
                    }
                }
                "stats" => {
                    let text = ui.get_editor_text().to_string();
                    let lines = text.lines().count().max(1);
                    let chars = text.chars().count();
                    let bytes = text.len();
                    ui.set_status(format!("{lines} lines  •  {} words  •  {chars} chars  •  {bytes} bytes", count_words(&text)).into());
                }
                "clear" => { ui.set_editor_text("".into()); ui.set_is_dirty(true); ui.set_status("Document cleared".into()); }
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
                value if value.starts_with("transform:") => {
                    let key = value.strip_prefix("transform:").unwrap_or("");
                    if let Some(updated) = transform_text(&ui.get_editor_text().to_string(), key) {
                        ui.set_editor_text(updated.into());
                        ui.set_is_dirty(true);
                        ui.set_status(format!("Applied text operation: {key}").into());
                    } else {
                        ui.set_status(format!("Unknown text operation: {key}").into());
                    }
                }
                value if value.starts_with("keywords:") => {
                    let language = value.strip_prefix("keywords:").unwrap_or("");
                    let words = snippets::keywords(language);
                    let mut current = ui.get_editor_text().to_string();
                    if !current.is_empty() && !current.ends_with('\n') { current.push('\n'); }
                    current.push_str(&words.replace(' ', "\n"));
                    ui.set_editor_text(current.into());
                    ui.set_is_dirty(true);
                    ui.set_status(format!("{language} keyword catalog loaded").into());
                }
                value if value.starts_with("snippet:") => {
                    let mut parts = value.splitn(3, ':');
                    let _ = parts.next();
                    let language = parts.next().unwrap_or("");
                    let name = parts.next().unwrap_or("");
                    if let Some(template) = snippets::snippet(language, name) {
                        let mut text = ui.get_editor_text().to_string();
                        if !text.is_empty() && !text.ends_with('\n') { text.push('\n'); }
                        text.push_str(template);
                        ui.set_editor_text(text.into());
                        ui.set_is_dirty(true);
                        ui.set_status(format!("{language} snippet inserted: {name}").into());
                    }
                }
                "close-menu" => {}
                _ => {
                    ui.set_status(format!("{} is planned for the next editor pass", action).into())
                }
            }
        }
    });

    window.run()
}
