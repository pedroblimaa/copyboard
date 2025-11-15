use std::{thread, time::Duration};
use firestore::*;
use serde::{Deserialize, Serialize};

use crate::{
    config::globals::CONFIG,
    models::clipboard::{SharedClipboard, SharedLastClip, StartClipboardWatcherInfo},
    services::{auth_service, clipboard_service},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ClipboardDoc {
    content: String,
    timestamp: i64,
    device_id: String,
}

pub fn start_firestore_watch(info: StartClipboardWatcherInfo) {
    let file_pushed = info.file_pushed.clone();
    let clipboard = info.clipboard.clone();
    let last_clipboard = info.last_clipboard.clone();

    thread::spawn(move || {
        let token_data = match auth_service::get_token_data() {
            Ok(data) => data,
            Err(_) => {
                thread::sleep(Duration::from_secs(5));
                start_firestore_watch(info);
                return;
            }
        };

        let user_id = token_data.user_id.clone();
        let device_id = token_data.device_id.clone();

        // Start Tokio runtime for async Firestore listener
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async move {
            loop {
                match listen_to_firestore(
                    &user_id,
                    &device_id,
                    clipboard.clone(),
                    last_clipboard.clone(),
                    file_pushed.clone(),
                )
                .await
                {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("Firestore listener error: {}", e);
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    }
                }
            }
        });
    });
}

async fn listen_to_firestore(
    user_id: &str,
    device_id: &str,
    clipboard: SharedClipboard,
    last_clipboard: SharedLastClip,
    file_pushed: std::sync::Arc<std::sync::Mutex<bool>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let db = FirestoreDb::new(&CONFIG.project_id).await?;

    let doc_path = format!("clipboards/{}", user_id);

    loop {
        // Poll Firestore every second for changes (simpler than true listener)
        tokio::time::sleep(Duration::from_secs(1)).await;

        let mut file_pushed_guard = file_pushed.lock().unwrap();
        if *file_pushed_guard {
            *file_pushed_guard = false;
            drop(file_pushed_guard);
            continue;
        }
        drop(file_pushed_guard);

        let doc_result: Result<Option<ClipboardDoc>, _> = db
            .fluent()
            .select()
            .by_id_in("clipboards")
            .obj()
            .one(user_id)
            .await;

        match doc_result {
            Ok(Some(doc)) => {
                // Check if it's from a different device
                if doc.device_id != device_id {
                    clipboard_service::upadate_clipboard(
                        clipboard.clone(),
                        last_clipboard.clone(),
                        &doc.content,
                    );
                }
            }
            Ok(None) => {
                // Document doesn't exist yet
            }
            Err(e) => {
                eprintln!("Error reading Firestore document: {}", e);
            }
        }
    }
}
