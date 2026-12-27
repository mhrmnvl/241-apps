#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
source infra/environment.sh "$PWD"
export IMAGE_PREFIX="${IMAGE_PREFIX:-ghcr.io/mts241alikhlash/241-apps}"
project="${COMPOSE_PROJECT_NAME:-241-apps-platform}"
port="${GATEWAY_PORT:-8082}"
step=""
tmp="$(mktemp -d)"

finish() {
  local code=$?
  rm -rf "$tmp"
  if [[ "$code" -ne 0 && -n "$step" ]]; then
    echo "failed: $step" >&2
    compose ps -a --format '{{.Name}} {{.State}} {{.Health}}' || true
    echo "read the logs on the server: docker logs --tail 100 <name>"
  fi
}
trap finish EXIT

compose() {
  docker compose -f infra/compose/compose.yaml "$@" </dev/null
}

begin() {
  step="$1"
  echo "==> $step"
}

tags_of() {
  local folder="$tmp/$1/infra/scripts"
  mkdir -p "$folder"
  git show "$1:infra/scripts/image-tags.sh" >"$folder/image-tags.sh"
  GIT_DIR="$(git rev-parse --absolute-git-dir)" bash "$folder/image-tags.sh" "$1"
}

docker_folder="$(docker info --format '{{.DockerRootDir}}')"
if (("$(df --output=avail -k "$docker_folder" | tail -1)" < 5 * 1024 * 1024)); then
  echo "less than 5 GB is free in $docker_folder" >&2
  exit 1
fi

holders="$(docker ps --format '{{.Names}}'$'\t''{{.Ports}}' | awk -F'\t' -v port=":$port->" 'index($2, port) { print $1 }')"
for name in $holders; do
  if [[ "$(docker inspect --format '{{index .Config.Labels "com.docker.compose.project"}}' "$name")" != "$project" ]]; then
    echo "port $port is used by container $name, which is not part of $project; stop it first" >&2
    exit 1
  fi
done
if [[ -z "$holders" && "$(ss -ltnH "sport = :$port")" == *LISTEN* ]]; then
  echo "port $port is used by another program" >&2
  exit 1
fi

commit="$(git rev-parse HEAD)"
tags_of "$commit" >"$tmp/tags"
while read -r tag; do
  export "${tag?}"
done <"$tmp/tags"

if ! compose config --quiet >/dev/null 2>&1; then
  echo "the Compose file or the settings files cannot be read; see \"Check the settings\" in docs/guides/server.md" >&2
  exit 1
fi

active="$(compose config --services)"

if [[ "${RELEASE_BRANCH:-main}" == dev ]]; then
  for rule in DATABASE_URL=_dev S3_BUCKET=-dev; do
    wrong="$(grep -hE "^${rule%%=*}=" "$SETTINGS_DIR"/*-service.env | grep -vcE -- "${rule#*=}'?$" || true)"
    if [[ "$wrong" != 0 ]]; then
      echo "$wrong settings files have a ${rule%%=*} that does not end with ${rule#*=}; the dev site must not touch production" >&2
      exit 1
    fi
  done
fi

begin "pull"
timeout --kill-after=30 900 docker compose -f infra/compose/compose.yaml pull --policy missing </dev/null

for service in $(sed -nE 's/^  ([a-z]+)-service:$/\1/p' infra/compose/compose.yaml); do
  grep -qx "$service-service" <<<"$active" || continue
  begin "migrate $service"
  compose run --rm --no-deps "$service-service" --migrate
done

begin "start"
compose up -d --wait --wait-timeout 300 --remove-orphans

while read -r host path; do
  grep -qx "${path#/health/}-service" <<<"$active" || continue
  begin "health $host$path"
  curl -fsS -m 10 --retry 6 --retry-delay 5 --retry-all-errors -o /dev/null -H "Host: $host" "http://127.0.0.1:$port$path" </dev/null
done <infra/gateway/health-checks.txt

begin "remember the commit"
current="$(git rev-parse --verify --quiet refs/deploy/current || true)"
if [[ -n "$current" && "$current" != "$commit" ]]; then
  git update-ref refs/deploy/previous "$current"
fi
git update-ref refs/deploy/current "$commit"

begin "remove old images"
previous="$(git rev-parse --verify --quiet refs/deploy/previous || true)"
if [[ -n "$previous" ]]; then
  tags_of "$previous" >>"$tmp/tags"
fi
docker image ls --format '{{.Repository}}:{{.Tag}}' >"$tmp/images"
while read -r image; do
  tag="${image##*:}"
  if [[ "$image" == "$IMAGE_PREFIX"/* && "$tag" =~ ^[0-9a-f]{16}$ ]] && ! grep -q "=$tag\$" "$tmp/tags"; then
    docker image rm "$image" >/dev/null || echo "$image stays"
  fi
done <"$tmp/images"

echo "==> deployed $commit"
