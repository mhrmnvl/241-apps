#!/usr/bin/env bash
set -euo pipefail

unit=/etc/systemd/system/241-apps-backup.service
case "$*" in
  "reload nginx") nginx -s reload ;;
  "start 241-apps-backup.service")
    while IFS='=' read -r name value; do
      value=${value#\"}
      export "$name=${value%\"}"
    done </etc/241-apps/backup.env
    "$(sed -n 's/^ExecStart=//p' "$unit")"
    ;;
  "show --property=ExecStart 241-apps-backup.service") grep '^ExecStart=' "$unit" ;;
  *)
    echo "no stand-in for systemctl $*" >&2
    exit 1
    ;;
esac
