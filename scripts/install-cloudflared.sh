#!/usr/bin/env bash
# Install the official Cloudflare Tunnel client. No account is needed for a
# quick trycloudflare.com URL, but that URL changes when the process restarts.
set -Eeuo pipefail
[[ "$(id -u)" -eq 0 ]] || { echo "run as root" >&2; exit 1; }
if command -v cloudflared >/dev/null; then
  cloudflared --version
  exit 0
fi
case "$(uname -m)" in
  x86_64|amd64) arch=amd64 ;;
  aarch64|arm64) arch=arm64 ;;
  armv7l) arch=arm ;;
  *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
esac
tmp="$(mktemp)"
curl -fL --retry 3 "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-$arch" -o "$tmp"
install -m 755 "$tmp" /usr/local/bin/cloudflared
rm -f "$tmp"
cloudflared --version
