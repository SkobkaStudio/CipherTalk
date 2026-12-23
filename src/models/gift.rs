use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::models::user::PublicUser;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct GiftCatalogItem {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub emoji: String,
    pub price: i64,
    pub rarity: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserGift {
    pub id: i64,
    pub gift: GiftCatalogItem,
    pub sender: Option<PublicUser>,
    pub recipient_id: i64,
    pub message: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SendGiftRequest {
    pub chat_id: i64,
    pub gift_id: i64,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct SendGiftResponse {
    pub gift: UserGift,
    pub star_balance: i64,
}
