#!/usr/bin/env bash

notify_failure() {
  if [[ -z ${TELEGRAM_BOT_TOKEN:-} || -z ${TELEGRAM_CHAT_ID:-} ]]; then
    echo "Telegram is not configured, no alert sent" >&2
    return 0
  fi
  printf 'url = "%s/bot%s/sendMessage"\n' "${TELEGRAM_API_URL:-https://api.telegram.org}" "$TELEGRAM_BOT_TOKEN" |
    curl -K - -fsS -m 30 -o /dev/null --data-urlencode "chat_id=$TELEGRAM_CHAT_ID" --data-urlencode "text=$1" ||
    echo "Telegram alert failed" >&2
}
