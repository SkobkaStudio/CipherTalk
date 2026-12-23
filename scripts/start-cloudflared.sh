#!/usr/bin/env bash
# Quick (zero-account) Cloudflare Tunnel to the local CipherTalk app.
# For a stable hostname use a named tunnel + CLOUDFLARE_TUNNEL_TOKEN.
set -Eeuo pipefail
command -v cloudflared >/dev/null || { echo "Run scripts/install-cloudflared.sh first" >&2; exit 1; }
if [[ -n "${CLOUDFLARE_TUNNEL_TOKEN:-}" ]]; then
  exec cloudflared tunnel --no-autoupdate run --token "$CLOUDFLARE_TUNNEL_TOKEN"
fi
exec cloudflared tunnel --no-autoupdate --protocol http2 --url http://127.0.0.1:8081
