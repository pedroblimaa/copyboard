use super::local_config::{FIREBASE_API_KEY, FIREBASE_AUTH_DOMAIN, FIREBASE_PROJECT_ID};

pub struct AppConfig {
    pub api_key: String,
    pub project_id: String,
    pub auth_domain: String,
}

impl AppConfig {
    pub fn init() -> Self {
        AppConfig {
            api_key: FIREBASE_API_KEY.to_string(),
            project_id: FIREBASE_PROJECT_ID.to_string(),
            auth_domain: FIREBASE_AUTH_DOMAIN.to_string(),
        }
    }
}
