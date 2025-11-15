use std::error::Error;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use crate::config::globals::CONFIG;

#[derive(Serialize, Deserialize, Debug)]
pub struct SignUpResponse {
    #[serde(rename = "idToken")]
    pub id_token: String,
    #[serde(rename = "refreshToken")]
    pub refresh_token: String,
    #[serde(rename = "expiresIn")]
    pub expires_in: String,
    #[serde(rename = "localId")]
    pub local_id: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RefreshTokenResponse {
    #[serde(rename = "id_token")]
    pub id_token: String,
    #[serde(rename = "refresh_token")]
    pub refresh_token: String,
    #[serde(rename = "expires_in")]
    pub expires_in: String,
    #[serde(rename = "user_id")]
    pub user_id: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ClipboardDocument {
    pub content: String,
    pub timestamp: i64,
    pub device_id: String,
}

pub fn sign_in_anonymously() -> Result<SignUpResponse, Box<dyn Error>> {
    let client = Client::new();
    let url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:signUp?key={}",
        CONFIG.api_key
    );

    let body = serde_json::json!({
        "returnSecureToken": true
    });

    let res = client
        .post(&url)
        .json(&body)
        .send()?;

    if !res.status().is_success() {
        let status = res.status();
        let error_text = res.text().unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("Firebase auth error: {} - {}", status, error_text).into());
    }

    let response = res.json::<SignUpResponse>()?;
    Ok(response)
}

pub fn refresh_id_token(refresh_token: String) -> Result<RefreshTokenResponse, Box<dyn Error>> {
    let client = Client::new();
    let url = format!(
        "https://securetoken.googleapis.com/v1/token?key={}",
        CONFIG.api_key
    );

    let body = serde_json::json!({
        "grant_type": "refresh_token",
        "refresh_token": refresh_token
    });

    let res = client
        .post(&url)
        .json(&body)
        .send()?;

    if !res.status().is_success() {
        let status = res.status();
        let error_text = res.text().unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("Firebase token refresh error: {} - {}", status, error_text).into());
    }

    let response = res.json::<RefreshTokenResponse>()?;
    Ok(response)
}

pub fn update_clipboard_document(
    user_id: &str,
    content: &str,
    device_id: &str,
    id_token: &str,
) -> Result<(), Box<dyn Error>> {
    let client = Client::new();
    let url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/clipboards/{}",
        CONFIG.project_id, user_id
    );

    let timestamp = chrono::Utc::now().timestamp();
    
    let body = serde_json::json!({
        "fields": {
            "content": {
                "stringValue": content
            },
            "timestamp": {
                "integerValue": timestamp.to_string()
            },
            "device_id": {
                "stringValue": device_id
            }
        }
    });

    let res = client
        .patch(&url)
        .header("Authorization", format!("Bearer {}", id_token))
        .json(&body)
        .send()?;

    if !res.status().is_success() {
        let status = res.status();
        let error_text = res.text().unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("Firestore write error: {} - {}", status, error_text).into());
    }

    Ok(())
}
