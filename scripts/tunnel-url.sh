#!/usr/bin/env bash
# Print the current public Cloudflare quick-tunnel URL (it changes on restart).
set -euo pipefail
journalctl -u ciphertalk-cloudflared -n 400 --no-pager 2>/dev/null \
  | grep -Eo 'https://[a-z0-9-]+\.trycloudflare\.com' \
  | tail -1 || {
    echo "No trycloudflare URL yet. Check: systemctl status ciphertalk-cloudflared" >&2
    exit 1
  }
