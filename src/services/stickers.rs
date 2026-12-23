use std::collections::HashMap;

use sqlx::PgPool;

use crate::{
    models::{
        media::AttachmentDto,
        message::MessageDto,
        sticker::{CreateStickerPackRequest, StickerPack},
    },
    services::{media, messages},
    state::AppState,
    utils::error::{AppError, AppResult},
};

#[derive(Debug, sqlx::FromRow)]
struct PackRow {
    id: i64,
    title: String,
    emoji: String,
    is_default: bool,
}

#[derive(Debug, sqlx::FromRow)]
struct ItemRow {
    pack_id: i64,
    id: i64,
    kind: String,
    file_name: String,
    mime_type: String,
    size_bytes: i64,
    width: Option<i32>,
    height: Option<i32>,
    duration_ms: Option<i32>,
    thumbnail_key: Option<String>,
}

impl ItemRow {
    fn into_dto(self) -> AttachmentDto {
        AttachmentDto {
            id: self.id,
            kind: self.kind,
            file_name: self.file_name,
            mime_type: self.mime_type,
            size_bytes: self.size_bytes,
            width: self.width,
            height: self.height,
            duration_ms: self.duration_ms,
            content_url: format!("/api/attachments/{}/content", self.id),
            thumbnail_url: self
                .thumbnail_key
                .map(|_| format!("/api/attachments/{}/thumbnail", self.id)),
        }
    }
}

pub async fn ensure_default(pool: &PgPool, user_id: i64) -> AppResult<i64> {
    if let Some(id) = sqlx::query_scalar!(
        "SELECT id FROM sticker_packs WHERE owner_id = $1 AND is_default LIMIT 1",
        user_id
    )
    .fetch_optional(pool)
    .await?
    {
        return Ok(id);
    }
    let inserted = sqlx::query_scalar!(
        r#"
        INSERT INTO sticker_packs (owner_id, title, emoji, is_default)
        VALUES ($1, 'Мои стикеры', '😀', true)
        ON CONFLICT (owner_id) WHERE is_default DO NOTHING
        RETURNING id
        "#,
        user_id
    )
    .fetch_optional(pool)
    .await?;
    if let Some(id) = inserted {
        return Ok(id);
    }
    sqlx::query_scalar!(
        "SELECT id FROM sticker_packs WHERE owner_id = $1 AND is_default LIMIT 1",
        user_id
    )
    .fetch_one(pool)
    .await
    .map_err(|_| AppError::Internal(anyhow::anyhow!("default sticker pack missing")))
    .map(Ok)?
}

pub async fn list_packs(state: &AppState, user_id: i64) -> AppResult<Vec<StickerPack>> {
    ensure_default(&state.pool, user_id).await?;
    let packs = sqlx::query_as!(
        PackRow,
        "SELECT id, title, emoji, is_default FROM sticker_packs WHERE owner_id = $1 ORDER BY is_default DESC, created_at, id",
        user_id
    )
    .fetch_all(&state.pool)
    .await?;
    if packs.is_empty() {
        return Ok(Vec::new());
    }
    let pack_ids = packs.iter().map(|pack| pack.id).collect::<Vec<_>>();
    let items = sqlx::query_as!(
        ItemRow,
        r#"
        SELECT spi.pack_id, a.id, a.kind, a.file_name, a.mime_type, a.size_bytes,
               a.width, a.height, a.duration_ms, a.thumbnail_key
        FROM sticker_pack_items spi
        JOIN attachments a ON a.id = spi.attachment_id
        WHERE spi.pack_id = ANY($1) AND a.kind = 'sticker'
        ORDER BY spi.pack_id, spi.position, spi.added_at
        "#,
        &pack_ids
    )
    .fetch_all(&state.pool)
    .await?;
    let mut by_pack: HashMap<i64, Vec<AttachmentDto>> = HashMap::new();
    for item in items {
        by_pack
            .entry(item.pack_id)
            .or_default()
            .push(item.into_dto());
    }
    Ok(packs
        .into_iter()
        .map(|pack| StickerPack {
            id: pack.id,
            title: pack.title,
            emoji: pack.emoji,
            is_default: pack.is_default,
            items: by_pack.remove(&pack.id).unwrap_or_default(),
        })
        .collect())
}

pub async fn create_pack(
    state: &AppState,
    user_id: i64,
    req: CreateStickerPackRequest,
) -> AppResult<StickerPack> {
    let title = req.title.trim();
    if !(1..=48).contains(&title.chars().count()) {
        return Err(AppError::Validation(
            "Название набора: от 1 до 48 символов".into(),
        ));
    }
    let emoji = if req.emoji.trim().is_empty() {
        "😀".to_owned()
    } else {
        req.emoji.trim().chars().take(8).collect()
    };
    let id = sqlx::query_scalar!(
        "INSERT INTO sticker_packs (owner_id, title, emoji) VALUES ($1, $2, $3) RETURNING id",
        user_id,
        title,
        emoji
    )
    .fetch_one(&state.pool)
    .await?;
    Ok(StickerPack {
        id,
        title: title.to_owned(),
        emoji,
        is_default: false,
        items: Vec::new(),
    })
}

pub async fn add_item(
    state: &AppState,
    user_id: i64,
    pack_id: i64,
    attachment_id: i64,
) -> AppResult<()> {
    let pack = sqlx::query_scalar!("SELECT owner_id FROM sticker_packs WHERE id = $1", pack_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Набор не найден".into()))?;
    if pack != user_id {
        return Err(AppError::Forbidden("Это чужой набор стикеров".into()));
    }
    let attachment = sqlx::query!(
        "SELECT uploader_id, kind FROM attachments WHERE id = $1",
        attachment_id
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Стикер не найден".into()))?;
    if attachment.uploader_id != user_id || attachment.kind != media::KIND_STICKER {
        return Err(AppError::Forbidden(
            "В набор можно добавить только свой стикер".into(),
        ));
    }
    let position = sqlx::query_scalar!(
        "SELECT COALESCE(MAX(position), 0) + 1 FROM sticker_pack_items WHERE pack_id = $1",
        pack_id
    )
    .fetch_one(&state.pool)
    .await?
    .unwrap_or(1);
    sqlx::query!(
        r#"
        INSERT INTO sticker_pack_items (pack_id, attachment_id, position)
        VALUES ($1, $2, $3)
        ON CONFLICT (pack_id, attachment_id) DO NOTHING
        "#,
        pack_id,
        attachment_id,
        position
    )
    .execute(&state.pool)
    .await?;
    Ok(())
}

pub async fn add_to_default(state: &AppState, user_id: i64, attachment_id: i64) -> AppResult<()> {
    let default_id = ensure_default(&state.pool, user_id).await?;
    add_item(state, user_id, default_id, attachment_id).await
}

pub async fn remove_item(
    state: &AppState,
    user_id: i64,
    pack_id: i64,
    attachment_id: i64,
) -> AppResult<()> {
    let deleted = sqlx::query!(
        r#"
        DELETE FROM sticker_pack_items spi
        USING sticker_packs p
        WHERE spi.pack_id = p.id AND spi.pack_id = $1
          AND spi.attachment_id = $2 AND p.owner_id = $3
        "#,
        pack_id,
        attachment_id,
        user_id
    )
    .execute(&state.pool)
    .await?;
    if deleted.rows_affected() == 0 {
        return Err(AppError::NotFound("Стикер в наборе не найден".into()));
    }
    Ok(())
}

pub async fn delete_pack(state: &AppState, user_id: i64, pack_id: i64) -> AppResult<()> {
    let pack = sqlx::query!(
        "SELECT owner_id, is_default FROM sticker_packs WHERE id = $1",
        pack_id
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Набор не найден".into()))?;
    if pack.owner_id != user_id {
        return Err(AppError::Forbidden("Это чужой набор стикеров".into()));
    }
    if pack.is_default {
        return Err(AppError::Validation("Базовый набор удалить нельзя".into()));
    }
    sqlx::query!("DELETE FROM sticker_packs WHERE id = $1", pack_id)
        .execute(&state.pool)
        .await?;
    Ok(())
}

pub async fn send_item(
    state: &AppState,
    user_id: i64,
    pack_id: i64,
    attachment_id: i64,
    chat_id: i64,
) -> AppResult<MessageDto> {
    let owner = sqlx::query_scalar!("SELECT owner_id FROM sticker_packs WHERE id = $1", pack_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Набор не найден".into()))?;
    if owner != user_id {
        return Err(AppError::Forbidden("Это чужой набор стикеров".into()));
    }
    let item = sqlx::query!(
        r#"
        SELECT a.kind, a.file_name, a.mime_type, a.size_bytes, a.storage_key,
               a.width, a.height, a.duration_ms
        FROM sticker_pack_items spi
        JOIN attachments a ON a.id = spi.attachment_id
        WHERE spi.pack_id = $1 AND spi.attachment_id = $2
        "#,
        pack_id,
        attachment_id
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Стикер не найден".into()))?;
    if item.kind != media::KIND_STICKER {
        return Err(AppError::Validation("Это не стикер".into()));
    }

    let key = format!("{}.gif", media::random_key());
    let source = state.cfg.upload_dir.join(&item.storage_key);
    let target = state.cfg.upload_dir.join(&key);
    tokio::fs::copy(&source, &target)
        .await
        .map_err(|err| AppError::Internal(anyhow::anyhow!("cannot copy sticker: {err}")))?;

    let attachment_row = sqlx::query_scalar!(
        r#"
        INSERT INTO attachments
            (uploader_id, chat_id, kind, file_name, mime_type, size_bytes,
             width, height, duration_ms, storage_key)
        VALUES ($1, $2, 'sticker', 'sticker.gif', 'image/gif', $3, $4, $5, $6, $7)
        RETURNING id
        "#,
        user_id,
        chat_id,
        item.size_bytes,
        item.width,
        item.height,
        item.duration_ms,
        key
    )
    .fetch_one(&state.pool)
    .await;
    let attachment_id = match attachment_row {
        Ok(id) => id,
        Err(err) => {
            let _ = tokio::fs::remove_file(&target).await;
            return Err(err.into());
        }
    };

    match messages::send(state, chat_id, user_id, "", None, Some(attachment_id)).await {
        Ok(message) => Ok(message),
        Err(err) => {
            let _ = sqlx::query!(
                "DELETE FROM attachments WHERE id = $1 AND message_id IS NULL",
                attachment_id
            )
            .execute(&state.pool)
            .await;
            let _ = tokio::fs::remove_file(&target).await;
            Err(err)
        }
    }
}
