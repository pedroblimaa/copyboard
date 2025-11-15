use std::error::Error;
use chrono::Utc;
use uuid::Uuid;

use crate::{api::firebase, utils::file_utils};

pub fn handle_auth() {
    let _ = match get_token_data() {
        Ok(_) => return,
        Err(_) => {}
    };

    // Anonymous sign-in
    match firebase::sign_in_anonymously() {
        Ok(response) => {
            let expires_in: u64 = response.expires_in.parse().unwrap_or(3600);
            let time_now = Utc::now().timestamp() as u64;
            let expires_at = time_now + expires_in;
            
            let device_id = Uuid::new_v4().to_string();

            let token_data = crate::models::token::TokenData {
                user_id: response.local_id,
                id_token: response.id_token,
                refresh_token: response.refresh_token,
                expires_at: expires_at.to_string(),
                device_id,
            };

            file_utils::save_token_to_file(&token_data);
        }
        Err(e) => {
            eprintln!("Failed to authenticate with Firebase: {}", e);
        }
    }
}

pub fn get_token_data() -> Result<crate::models::token::TokenData, Box<dyn Error>> {
    let token = file_utils::get_token_from_file()?;
    let expires_at: i64 = token.expires_at.parse()?;
    let refresh_token = token.refresh_token.clone();

    let time_now = Utc::now().timestamp();

    if expires_at > time_now {
        return Ok(token);
    }

    // Refresh token
    let token_response = firebase::refresh_id_token(refresh_token)?;
    let expires_in: u64 = token_response.expires_in.parse().unwrap_or(3600);
    let time_now = Utc::now().timestamp() as u64;
    let expires_at = time_now + expires_in;

    let token_data = crate::models::token::TokenData {
        user_id: token_response.user_id,
        id_token: token_response.id_token,
        refresh_token: token_response.refresh_token,
        expires_at: expires_at.to_string(),
        device_id: token.device_id, // Keep existing device_id
    };

    file_utils::save_token_to_file(&token_data);

    Ok(token_data)
}
