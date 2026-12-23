#!/bin/sh
set -eu

case ${1:-} in
  --migrate)
    db=${DATABASE_URL##*/}
    db=${db%%_*}
    [ "$(psql "$DATABASE_URL" -XqAtc "SELECT to_regclass('public._sqlx_migrations') IS NULL")" = t ] || exit 0
    for file in "/services/$db-service/migrations"/*.sql; do
      psql "$DATABASE_URL" -Xq1 -v ON_ERROR_STOP=1 -f "$file"
    done
    psql "$DATABASE_URL" -Xqc 'CREATE TABLE _sqlx_migrations (version bigint PRIMARY KEY)'
    ;;
  old) exec busybox-extras httpd -f -p 8080 -h /old ;;
  *) exec busybox-extras httpd -f -p "$PORT" -h /www ;;
esac
