use axum::{extract::State, Extension, Json};

use crate::{
    models::{
        auth::AuthUser,
        rtc::{IceServer, RtcConfig},
    },
    state::AppState,
};

pub async fn config(
    State(state): State<AppState>,
    Extension(_auth): Extension<AuthUser>,
) -> Json<RtcConfig> {
    let mut ice_servers = vec![IceServer {
        urls: state.cfg.stun_urls.clone(),
        username: None,
        credential: None,
    }];
    if !state.cfg.turn_urls.is_empty() {
        ice_servers.push(IceServer {
            urls: state.cfg.turn_urls.clone(),
            username: state.cfg.turn_username.clone(),
            credential: state.cfg.turn_credential.clone(),
        });
    }
    Json(RtcConfig { ice_servers })
}
