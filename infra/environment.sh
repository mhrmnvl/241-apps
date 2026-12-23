#!/usr/bin/env bash
if [[ "$(basename "$1")" == 241-apps-dev ]]; then
  set -a
  source "$(dirname "${BASH_SOURCE[0]}")/dev-site.conf"
  set +a
fi
