use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use crate::{
    api::firebase,
    models::clipboard::{SharedClipboard, SharedLastClip, StartClipboardWatcherInfo},
    services::auth_service,
};

const CLIPBOARD_WATCHER_DELAY_MS: u64 = 500;

pub fn start_clipboard_watcher(info: &StartClipboardWatcherInfo) {
    let clipboard = info.clipboard.clone();
    let last_clipboard = info.last_clipboard.clone();
    let file_pushed = info.file_pushed.clone();

    thread::spawn(move || loop {
        handle_clipboard_iteration(
            clipboard.clone(),
            last_clipboard.clone(),
            file_pushed.clone(),
        );
        thread::sleep(Duration::from_millis(CLIPBOARD_WATCHER_DELAY_MS));
    });
}

pub fn upadate_clipboard(clipboard: SharedClipboard, last_clipboard: SharedLastClip, text: &str) {
    let mut clipboard = clipboard.lock().unwrap();
    clipboard.set_text(text.to_string()).unwrap();

    let mut last_clipboard = last_clipboard.lock().unwrap();
    *last_clipboard = text.to_string();
}

fn handle_clipboard_iteration(
    clipboard: SharedClipboard,
    last_clipboard: SharedLastClip,
    file_pushed: Arc<Mutex<bool>>,
) {
    let mut clipboard = clipboard.lock().unwrap();
    let mut last_clipboard = last_clipboard.lock().unwrap();
    let last_text = last_clipboard.clone();

    if last_text.is_empty() {
        *last_clipboard = clipboard.get_text().unwrap_or_default();
        return;
    }

    let current_text = match clipboard.get_text().ok() {
        Some(text) => text,
        None => return,
    };

    if last_text != current_text {
        *last_clipboard = current_text.clone();

        let token_data = match auth_service::get_token_data() {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Failed to get token data: {}", e);
                return;
            }
        };

        let mut file_pushed = file_pushed.lock().unwrap();
        *file_pushed = true;

        match firebase::update_clipboard_document(
            &token_data.user_id,
            &last_clipboard,
            &token_data.device_id,
            &token_data.id_token,
        ) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("Failed to update clipboard in Firestore: {}", e);
                *file_pushed = false;
            }
        }
    }
}
