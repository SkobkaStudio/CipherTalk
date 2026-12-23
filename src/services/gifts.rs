use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{
    models::{
        gift::{GiftCatalogItem, SendGiftRequest, SendGiftResponse, UserGift},
        user::PublicUser,
        ws::ServerEvent,
    },
    services::chats,
    state::AppState,
    utils::error::{AppError, AppResult},
};

#[derive(Debug, sqlx::FromRow)]
struct GiftRow {
    id: i64,
    recipient_id: i64,
    message: String,
    created_at: DateTime<Utc>,
    gift_id: i64,
    slug: String,
    name: String,
    emoji: String,
    price: i64,
    rarity: String,
    description: String,
    sender_id: Option<i64>,
    sender_username: Option<String>,
    sender_display_name: Option<String>,
    sender_bio: Option<String>,
    sender_avatar_url: Option<String>,
    sender_last_seen_at: Option<DateTime<Utc>>,
}

impl GiftRow {
    fn into_gift(self) -> UserGift {
        let sender = match (
            self.sender_id,
            self.sender_username,
            self.sender_display_name,
        ) {
            (Some(id), Some(username), Some(display_name)) => Some(PublicUser {
                id,
                username,
                display_name,
                bio: self.sender_bio.unwrap_or_default(),
                avatar_url: self.sender_avatar_url,
                last_seen_at: self.sender_last_seen_at,
            }),
            _ => None,
        };
        let gift = GiftCatalogItem {
            id: self.gift_id,
            slug: self.slug,
            name: self.name,
            emoji: self.emoji,
            price: self.price,
            rarity: self.rarity,
            description: self.description,
        };
        UserGift {
            id: self.id,
            gift,
            sender,
            recipient_id: self.recipient_id,
            message: self.message,
            created_at: self.created_at,
        }
    }
}

pub async fn catalog(pool: &PgPool) -> AppResult<Vec<GiftCatalogItem>> {
    let gifts = sqlx::query_as!(
        GiftCatalogItem,
        r#"
        SELECT id, slug, name, emoji, price, rarity, description
        FROM gift_catalog
        ORDER BY sort_order, id
        "#
    )
    .fetch_all(pool)
    .await?;
    Ok(gifts)
}

pub async fn received(pool: &PgPool, user_id: i64) -> AppResult<Vec<UserGift>> {
    let rows = sqlx::query_as!(
        GiftRow,
        r#"
        SELECT ug.id, ug.recipient_id, ug.message, ug.created_at,
               g.id AS gift_id, g.slug, g.name, g.emoji, g.price, g.rarity, g.description,
               u.id AS "sender_id?",
               u.username AS "sender_username?",
               u.display_name AS "sender_display_name?",
               u.bio AS "sender_bio?",
               u.avatar_url AS "sender_avatar_url?",
               u.last_seen_at AS "sender_last_seen_at?"
        FROM user_gifts ug
        JOIN gift_catalog g ON g.id = ug.gift_id
        LEFT JOIN users u ON u.id = ug.sender_id
        WHERE ug.recipient_id = $1
        ORDER BY ug.created_at DESC, ug.id DESC
        LIMIT 100
        "#,
        user_id
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(GiftRow::into_gift).collect())
}

pub async fn send(
    state: &AppState,
    sender_id: i64,
    req: SendGiftRequest,
) -> AppResult<SendGiftResponse> {
    chats::require_membership(&state.pool, req.chat_id, sender_id).await?;

    let chat = sqlx::query!("SELECT kind FROM chats WHERE id = $1", req.chat_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Чат не найден".into()))?;
    if chat.kind != "private" {
        return Err(AppError::Validation(
            "Подарки можно дарить только в личном чате".into(),
        ));
    }

    let recipient_id = sqlx::query_scalar!(
        "SELECT user_id FROM chat_members WHERE chat_id = $1 AND user_id <> $2 LIMIT 1",
        req.chat_id,
        sender_id
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Validation("Собеседник не найден".into()))?;

    let message = req.message.trim().chars().take(280).collect::<String>();
    let price = sqlx::query_scalar!("SELECT price FROM gift_catalog WHERE id = $1", req.gift_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::Validation("Подарок не найден".into()))?;

    let mut tx = state.pool.begin().await?;
    let balance = sqlx::query_scalar!(
        "SELECT star_balance FROM users WHERE id = $1 FOR UPDATE",
        sender_id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Пользователь не найден".into()))?;
    if balance < price {
        return Err(AppError::Validation(
            "Недостаточно звёзд для этого подарка".into(),
        ));
    }
    let new_balance = balance - price;
    sqlx::query!(
        "UPDATE users SET star_balance = $2 WHERE id = $1",
        sender_id,
        new_balance
    )
    .execute(&mut *tx)
    .await?;
    let gift_id = sqlx::query_scalar!(
        r#"
        INSERT INTO user_gifts (sender_id, recipient_id, gift_id, message)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
        sender_id,
        recipient_id,
        req.gift_id,
        message
    )
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    let gift = fetch_gift(&state.pool, gift_id).await?;
    state
        .hub
        .publish(
            req.chat_id,
            ServerEvent::GiftReceived {
                chat_id: req.chat_id,
                gift: gift.clone(),
            },
        )
        .await;

    Ok(SendGiftResponse {
        gift,
        star_balance: new_balance,
    })
}

async fn fetch_gift(pool: &PgPool, gift_row_id: i64) -> AppResult<UserGift> {
    let row = sqlx::query_as!(
        GiftRow,
        r#"
        SELECT ug.id, ug.recipient_id, ug.message, ug.created_at,
               g.id AS gift_id, g.slug, g.name, g.emoji, g.price, g.rarity, g.description,
               u.id AS "sender_id?",
               u.username AS "sender_username?",
               u.display_name AS "sender_display_name?",
               u.bio AS "sender_bio?",
               u.avatar_url AS "sender_avatar_url?",
               u.last_seen_at AS "sender_last_seen_at?"
        FROM user_gifts ug
        JOIN gift_catalog g ON g.id = ug.gift_id
        LEFT JOIN users u ON u.id = ug.sender_id
        WHERE ug.id = $1
        "#,
        gift_row_id
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Подарок не найден".into()))?;
    Ok(row.into_gift())
}
