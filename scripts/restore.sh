#!/usr/bin/env bash
# Restore a CipherTalk backup. DESTRUCTIVE: replaces the current DB and uploads.
# Usage: scripts/restore.sh --db /path/db-....dump --uploads /path/uploads-....tar.gz --yes
set -Eeuo pipefail

APP_DIR="${APP_DIR:-/opt/ciphertalk}"
DB_NAME="${DB_NAME:-ciphertalk}"
SERVICE="${SERVICE:-ciphertalk}"
DB_FILE=""
UPLOAD_FILE=""
CONFIRM=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --db) DB_FILE="${2:?--db needs a path}"; shift 2 ;;
    --uploads) UPLOAD_FILE="${2:?--uploads needs a path}"; shift 2 ;;
    --yes) CONFIRM=1; shift ;;
    *) echo "Unknown argument: $1" >&2; exit 2 ;;
  esac
done

[[ "$(id -u)" -eq 0 ]] || { echo "restore.sh: запускать от root" >&2; exit 1; }
[[ "$CONFIRM" -eq 1 ]] || { echo "restore.sh: добавьте --yes, это заменит текущие данные" >&2; exit 1; }
[[ -f "$DB_FILE" ]] || { echo "restore.sh: нет файла $DB_FILE" >&2; exit 1; }
[[ -f "$UPLOAD_FILE" ]] || { echo "restore.sh: нет файла $UPLOAD_FILE" >&2; exit 1; }

# Make a rollback copy before touching the live system.
if [[ -x "$APP_DIR/scripts/backup.sh" ]]; then
  echo "[restore] safety backup..."
  "$APP_DIR/scripts/backup.sh" || { echo "restore.sh: safety backup failed" >&2; exit 1; }
fi

systemctl stop "$SERVICE"
trap 'systemctl start "$SERVICE" >/dev/null 2>&1 || true' EXIT

echo "[restore] database..."
runuser -u postgres -- dropdb --if-exists "$DB_NAME"
runuser -u postgres -- createdb -O ciphertalk "$DB_NAME"
runuser -u postgres -- pg_restore --no-owner --no-acl --role=ciphertalk --dbname="$DB_NAME" < "$DB_FILE"

echo "[restore] uploads..."
rm -rf "$APP_DIR/uploads"
tar -C "$APP_DIR" -xzf "$UPLOAD_FILE"
chown -R ciphertalk:ciphertalk "$APP_DIR/uploads"
chmod -R u+rwX,g+rX "$APP_DIR/uploads"

redis-cli FLUSHDB >/dev/null || true
systemctl start "$SERVICE"
trap - EXIT
sleep 3
systemctl is-active "$SERVICE"
curl -fsS --max-time 5 "http://127.0.0.1:8081/health/ready"
echo
echo "[restore] OK"
