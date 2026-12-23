#!/usr/bin/env bash
# Install Tailscale. Tailscale gives a private WireGuard address and usually a
# direct peer-to-peer path close to the ISP line rate. Login is interactive.
set -Eeuo pipefail
[[ "$(id -u)" -eq 0 ]] || { echo "run as root" >&2; exit 1; }
if ! command -v tailscale >/dev/null; then
  curl -fsSL https://tailscale.com/install.sh | sh
fi
systemctl enable --now tailscaled
echo "Next: tailscale up"
echo "Then: tailscale ip -4   and open http://<tailscale-ip>:8081 (or use HTTPS via tailscale serve)"
