use axum::{
    extract::{Path, State},
    Extension, Json,
};

use crate::{
    models::{
        auth::AuthUser,
        gift::{GiftCatalogItem, SendGiftRequest, SendGiftResponse, UserGift},
    },
    services::gifts,
    state::AppState,
    utils::error::AppResult,
};

pub async fn catalog(State(state): State<AppState>) -> AppResult<Json<Vec<GiftCatalogItem>>> {
    Ok(Json(gifts::catalog(&state.pool).await?))
}

pub async fn send(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<SendGiftRequest>,
) -> AppResult<Json<SendGiftResponse>> {
    Ok(Json(gifts::send(&state, auth.user_id, req).await?))
}

pub async fn received(
    State(state): State<AppState>,
    Extension(_auth): Extension<AuthUser>,
    Path(user_id): Path<i64>,
) -> AppResult<Json<Vec<UserGift>>> {
    Ok(Json(gifts::received(&state.pool, user_id).await?))
}
