-- ============================================================================
-- CipherTalk — reactions, gifts, stars and sticker packs
--
-- Additive migration: existing users/messages/uploads are preserved.
-- ============================================================================

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS star_balance BIGINT NOT NULL DEFAULT 1000;

ALTER TABLE users
    DROP CONSTRAINT IF EXISTS users_star_balance_nonnegative;
ALTER TABLE users
    ADD CONSTRAINT users_star_balance_nonnegative CHECK (star_balance >= 0);

CREATE TABLE IF NOT EXISTS message_reactions (
    message_id BIGINT      NOT NULL REFERENCES messages (id) ON DELETE CASCADE,
    user_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    emoji      TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (message_id, user_id, emoji),
    CONSTRAINT message_reactions_emoji_len
        CHECK (char_length(emoji) BETWEEN 1 AND 16)
);

CREATE INDEX IF NOT EXISTS message_reactions_message_idx
    ON message_reactions (message_id);

CREATE TABLE IF NOT EXISTS gift_catalog (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    slug        TEXT        NOT NULL UNIQUE,
    name        TEXT        NOT NULL,
    emoji       TEXT        NOT NULL,
    price       BIGINT      NOT NULL CHECK (price > 0),
    rarity      TEXT        NOT NULL DEFAULT 'common',
    description TEXT        NOT NULL DEFAULT '',
    sort_order  INTEGER     NOT NULL DEFAULT 100,
    CONSTRAINT gift_catalog_rarity_valid
        CHECK (rarity IN ('common', 'rare', 'epic', 'legendary'))
);

INSERT INTO gift_catalog (slug, name, emoji, price, rarity, description, sort_order) VALUES
    ('rose',       'Роза',          '🌹', 50,   'common',    'Классический знак внимания', 10),
    ('star',       'Звезда',        '⭐', 100,  'common',    'Яркий комплимент', 20),
    ('cake',       'Тортик',        '🎂', 150,  'common',    'Сладкий подарок', 30),
    ('bear',       'Мишка',         '🧸', 200,  'rare',      'Мягкое объятие', 40),
    ('snowflake',  'Снежинка',      '❄️', 250,  'rare',      'Новогоднее настроение', 50),
    ('champagne',  'Шампанское',    '🍾', 300,  'rare',      'За праздник!', 60),
    ('tree',       'Ёлочка',        '🎄', 350,  'rare',      'Праздничный символ', 70),
    ('polar',      'Белый мишка',   '🐻‍❄️', 400, 'rare',     'Редкий зимний друг', 80),
    ('heart',      'Сердце',        '💝', 500,  'epic',      'Большое сердце', 90),
    ('santa',      'Дед Мороз',     '🎅', 600,  'epic',      'Приносит подарки', 100),
    ('rocket',     'Ракета',        '🚀', 700,  'epic',      'К звёздам!', 110),
    ('diamond',    'Алмаз',         '💎', 800,  'epic',      'Сияющий подарок', 120),
    ('crown',      'Корона',        '👑', 1000, 'legendary', 'Королевский подарок', 130),
    ('galaxy',     'Галактика',     '🌌', 1500, 'legendary', 'Целая вселенная', 140)
ON CONFLICT (slug) DO NOTHING;

CREATE TABLE IF NOT EXISTS user_gifts (
    id           BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    sender_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    recipient_id BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    gift_id      BIGINT      NOT NULL REFERENCES gift_catalog (id),
    message      TEXT        NOT NULL DEFAULT '',
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT user_gifts_message_len CHECK (char_length(message) <= 280),
    CONSTRAINT user_gifts_no_self CHECK (sender_id <> recipient_id)
);

CREATE INDEX IF NOT EXISTS user_gifts_recipient_idx
    ON user_gifts (recipient_id, created_at DESC);
CREATE INDEX IF NOT EXISTS user_gifts_sender_idx
    ON user_gifts (sender_id, created_at DESC);

CREATE TABLE IF NOT EXISTS sticker_packs (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    owner_id   BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title      TEXT        NOT NULL,
    emoji      TEXT        NOT NULL DEFAULT '😀',
    is_default BOOLEAN     NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT sticker_packs_title_len CHECK (char_length(btrim(title)) BETWEEN 1 AND 48)
);

CREATE UNIQUE INDEX IF NOT EXISTS sticker_packs_one_default_idx
    ON sticker_packs (owner_id) WHERE is_default;
CREATE INDEX IF NOT EXISTS sticker_packs_owner_idx
    ON sticker_packs (owner_id, created_at);

CREATE TABLE IF NOT EXISTS sticker_pack_items (
    pack_id       BIGINT      NOT NULL REFERENCES sticker_packs (id) ON DELETE CASCADE,
    attachment_id BIGINT      NOT NULL REFERENCES attachments (id) ON DELETE CASCADE,
    position      INTEGER     NOT NULL DEFAULT 0,
    added_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (pack_id, attachment_id)
);

CREATE INDEX IF NOT EXISTS sticker_pack_items_pack_idx
    ON sticker_pack_items (pack_id, position, added_at);
