use super::AppState;
use crate::config::AdminMode;
use axum::{extract::State, Json};
use serde::Serialize;

#[derive(Serialize)]
pub struct ServicesEnabled {
    pub auth: bool,
    pub flamestore: bool,
    pub storage: bool,
    pub functions: bool,
}

#[derive(Serialize)]
pub struct AdminConfigResponse {
    pub mode: String,
    pub has_admin: bool,
    pub services_enabled: ServicesEnabled,
}

pub async fn get_admin_config(State(state): State<AppState>) -> Json<AdminConfigResponse> {
    let mode_str = match state.config.admin_mode {
        AdminMode::Password => "password",
        AdminMode::None => "none",
        AdminMode::ExternalJwt => "external_jwt",
    };

    let has_admin = state.store.count_admins().unwrap_or(0) > 0;

    Json(AdminConfigResponse {
        mode: mode_str.to_string(),
        has_admin,
        services_enabled: ServicesEnabled {
            auth: true,
            flamestore: true,
            storage: true,
            functions: true,
        },
    })
}
