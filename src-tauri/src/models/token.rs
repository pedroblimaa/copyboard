use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub struct TokenData {
    pub user_id: String,
    pub id_token: String,
    pub refresh_token: String,
    pub expires_at: String,
    pub device_id: String,
}