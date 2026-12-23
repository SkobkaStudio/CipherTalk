#!/usr/bin/env bash
# CipherTalk online backup: PostgreSQL custom dump + uploaded files.
# Safe to run while the service is active.
set -Eeuo pipefail

APP_DIR="${APP_DIR:-/opt/ciphertalk}"
DB_NAME="${DB_NAME:-ciphertalk}"
BACKUP_DIR="${BACKUP_DIR:-/var/backups/ciphertalk}"
KEEP_DAYS="${KEEP_DAYS:-14}"

if [[ "$(id -u)" -ne 0 ]]; then
  echo "backup.sh: запускать от root" >&2
  exit 1
fi
command -v pg_dump >/dev/null || { echo "backup.sh: pg_dump не найден" >&2; exit 1; }
command -v tar >/dev/null || { echo "backup.sh: tar не найден" >&2; exit 1; }

mkdir -p "$BACKUP_DIR"
chmod 700 "$BACKUP_DIR"
exec 9>"$BACKUP_DIR/.lock"
flock -n 9 || { echo "backup.sh: уже выполняется" >&2; exit 1; }

STAMP="$(date +%Y%m%d-%H%M%S)"
DB_TMP="$BACKUP_DIR/db-$STAMP.dump.part"
UP_TMP="$BACKUP_DIR/uploads-$STAMP.tar.gz.part"
trap 'rm -f "$DB_TMP" "$UP_TMP"' EXIT

echo "[backup] PostgreSQL $DB_NAME -> $BACKUP_DIR/db-$STAMP.dump"
runuser -u postgres -- pg_dump --format=custom --no-owner --no-acl "$DB_NAME" > "$DB_TMP"
mv "$DB_TMP" "$BACKUP_DIR/db-$STAMP.dump"
chmod 600 "$BACKUP_DIR/db-$STAMP.dump"

echo "[backup] uploads -> $BACKUP_DIR/uploads-$STAMP.tar.gz"
tar -C "$APP_DIR" -czf "$UP_TMP" uploads
mv "$UP_TMP" "$BACKUP_DIR/uploads-$STAMP.tar.gz"
chmod 600 "$BACKUP_DIR/uploads-$STAMP.tar.gz"

( cd "$BACKUP_DIR" && sha256sum "db-$STAMP.dump" "uploads-$STAMP.tar.gz" > "checksums-$STAMP.sha256" )
chmod 600 "$BACKUP_DIR/checksums-$STAMP.sha256"
printf '%s\n' "$STAMP" > "$BACKUP_DIR/latest"
chmod 600 "$BACKUP_DIR/latest"

# Keep a bounded history. Never delete the files referenced by `latest`.
LATEST_STAMP="$(cat "$BACKUP_DIR/latest" 2>/dev/null || true)"
while IFS= read -r file; do
  base="$(basename "$file")"
  if [[ -n "$LATEST_STAMP" && "$base" == *-"$LATEST_STAMP".* ]]; then
    continue
  fi
  rm -f -- "$file"
done < <(find "$BACKUP_DIR" -maxdepth 1 -type f \( -name 'db-*.dump' -o -name 'uploads-*.tar.gz' -o -name 'checksums-*.sha256' \) -mtime "+$KEEP_DAYS")

echo "[backup] OK: $STAMP"
