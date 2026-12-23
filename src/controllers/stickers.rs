use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};

use crate::{
    models::{
        auth::AuthUser,
        message::MessageDto,
        sticker::{
            AddStickerItemRequest, CreateStickerPackRequest, SendStickerRequest, StickerPack,
        },
    },
    services::stickers,
    state::AppState,
    utils::error::AppResult,
};

pub async fn list(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
) -> AppResult<Json<Vec<StickerPack>>> {
    Ok(Json(stickers::list_packs(&state, auth.user_id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<CreateStickerPackRequest>,
) -> AppResult<(StatusCode, Json<StickerPack>)> {
    let pack = stickers::create_pack(&state, auth.user_id, req).await?;
    Ok((StatusCode::CREATED, Json(pack)))
}

pub async fn add_item(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(pack_id): Path<i64>,
    Json(req): Json<AddStickerItemRequest>,
) -> AppResult<StatusCode> {
    stickers::add_item(&state, auth.user_id, pack_id, req.attachment_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn add_default(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<AddStickerItemRequest>,
) -> AppResult<StatusCode> {
    stickers::add_to_default(&state, auth.user_id, req.attachment_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove_item(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path((pack_id, attachment_id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    stickers::remove_item(&state, auth.user_id, pack_id, attachment_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(pack_id): Path<i64>,
) -> AppResult<StatusCode> {
    stickers::delete_pack(&state, auth.user_id, pack_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn send(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path((pack_id, attachment_id)): Path<(i64, i64)>,
    Json(req): Json<SendStickerRequest>,
) -> AppResult<Json<MessageDto>> {
    Ok(Json(
        stickers::send_item(&state, auth.user_id, pack_id, attachment_id, req.chat_id).await?,
    ))
}
