use serde::{Deserialize, Serialize};

use crate::models::media::AttachmentDto;

#[derive(Debug, Clone, Serialize)]
pub struct StickerPack {
    pub id: i64,
    pub title: String,
    pub emoji: String,
    pub is_default: bool,
    pub items: Vec<AttachmentDto>,
}

#[derive(Debug, Deserialize)]
pub struct CreateStickerPackRequest {
    pub title: String,
    #[serde(default)]
    pub emoji: String,
}

#[derive(Debug, Deserialize)]
pub struct AddStickerItemRequest {
    pub attachment_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct SendStickerRequest {
    pub chat_id: i64,
}
