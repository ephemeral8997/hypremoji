use std::{
    cell::RefCell,
    fs::File,
    process::{Command, Stdio},
    rc::Rc,
    thread,
    time::Duration,
};

use tempfile::NamedTempFile;

use crate::{config::app_config::AppConfig, utils::get_last_client};

const PASTE_RESTORE_DELAY: Duration = Duration::from_millis(250);

#[derive(Clone)]
pub struct ClipboardManager {
    focused_window_id: String,
    focused_window_class: String,
    chosen_emoji: Rc<RefCell<Option<String>>>,
    app_config: AppConfig,
}

impl ClipboardManager {
    pub fn send_emoji_to_focused_window(&self) {
        if let Some(emoji) = self.chosen_emoji.borrow().as_ref() {
            send_emoji(
                emoji,
                &self.focused_window_id,
                &self.focused_window_class,
                &self.app_config,
            );
        }
    }

    pub fn set_chosen_emoji(&self, emoji: String) {
        *self.chosen_emoji.borrow_mut() = Some(emoji);
    }
}

#[derive(Debug)]
struct OriginalClipboardContent {
    temp_file: Option<NamedTempFile>,
    mime_type: String,
}

pub fn get_clipboard_manager(config: &AppConfig) -> ClipboardManager {
    let last_client = get_last_client();
    let chosen_emoji: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    ClipboardManager {
        focused_window_id: last_client.address,
        focused_window_class: last_client.class,
        chosen_emoji,
        app_config: config.clone(),
    }
}

fn send_emoji(emoji: &str, window_id: &str, window_class: &str, config: &AppConfig) {
    // 1. Try to save the original clipboard content
    let original_clipboard_content = save_original_clipboard_content();

    // 2. Set the emoji to the clipboard.
    // wl-copy forks a background clipboard owner; redirect stdio to null so
    // inherited pipes cannot keep hypremoji or a parent caller alive.
    let emoji_status = Command::new("wl-copy")
        .arg("--type")
        .arg("text/plain")
        .arg("--")
        .arg(emoji)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    if let Err(e) = emoji_status {
        eprintln!("Failed to copy emoji to clipboard: {}", e);
        return;
    }

    println!(
        "Copying emoji to window: {} class: {}",
        window_id, window_class
    );

    // 3. Insert the emoji into the previously focused window
    let mods = if config.needs_shift_for_paste(window_class) {
        "CTRL SHIFT"
    } else {
        "CTRL"
    };

    let lua_dispatch = format!(
        "hl.dsp.send_shortcut({{ mods = \"{}\", key = \"V\", window = \"address:{}\"}})",
        mods, window_id
    );

    match Command::new("hyprctl")
        .arg("dispatch")
        .arg(&lua_dispatch)
        .output()
    {
        Ok(output) if !output.status.success() => {
            eprintln!(
                "hyprctl dispatch failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Err(e) => {
            eprintln!("Failed to execute hyprctl command: {}", e);
        }
        Ok(_) => {}
    }

    // 4. Wait briefly to ensure the target window processes Ctrl+V before restoring
    if original_clipboard_content.temp_file.is_some() {
        thread::sleep(PASTE_RESTORE_DELAY);
        set_element_to_clipboard(original_clipboard_content);
    }
}

fn save_original_clipboard_content() -> OriginalClipboardContent {
    let types_output = match Command::new("wl-paste").arg("--list-types").output() {
        Ok(output) => output,
        Err(e) => {
            eprintln!("Failed to list clipboard types: {}", e);
            return OriginalClipboardContent {
                temp_file: None,
                mime_type: "empty".to_string(),
            };
        }
    };

    let stdout = String::from_utf8_lossy(&types_output.stdout);

    if stdout.contains("Nothing is copied") || stdout.trim().is_empty() {
        return OriginalClipboardContent {
            temp_file: None,
            mime_type: "empty".to_string(),
        };
    }

    let (suffix, mime_type) = if stdout.contains("image/png") {
        (".png", "image/png")
    } else {
        (".txt", "text/plain")
    };

    let temp_file = match tempfile::Builder::new()
        .prefix("hypremoji_")
        .suffix(suffix)
        .tempfile()
    {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to create temp file: {}", e);
            return OriginalClipboardContent {
                temp_file: None,
                mime_type: mime_type.to_string(),
            };
        }
    };

    let output_handle = match temp_file.reopen() {
        Ok(handle) => handle,
        Err(e) => {
            eprintln!("Failed to reopen temp file for writing: {}", e);
            return OriginalClipboardContent {
                temp_file: None,
                mime_type: mime_type.to_string(),
            };
        }
    };

    let output = Command::new("wl-paste")
        .args(["--type", mime_type])
        .stdout(Stdio::from(output_handle))
        .stderr(Stdio::null())
        .status();

    let saved_file = match output {
        Ok(status) if status.success() => Some(temp_file),
        Ok(_) => None,
        Err(e) => {
            eprintln!("Failed to execute wl-paste for {}: {}", mime_type, e);
            None
        }
    };

    OriginalClipboardContent {
        temp_file: saved_file,
        mime_type: mime_type.to_string(),
    }
}

fn set_element_to_clipboard(occ: OriginalClipboardContent) {
    let Some(temp_file) = occ.temp_file else {
        return;
    };

    let input = match File::open(temp_file.path()) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to open clipboard backup file: {}", e);
            return;
        }
    };

    let mut command = Command::new("wl-copy");
    if occ.mime_type == "text/plain" {
        command.args(["--type", "text/plain"]);
    } else if occ.mime_type == "image/png" {
        command.args(["--type", "image/png"]);
    }

    // wl-copy forks a clipboard owner. Redirect stdio to null so it never
    // holds pipes open and keeps hypremoji alive.
    if let Err(e) = command
        .stdin(input)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
    {
        eprintln!("Failed to restore content to clipboard: {}", e);
    }

    // temp_file is dropped here and automatically removed by RAII.
}
