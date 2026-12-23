#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../../.." && pwd)
old_repo=${OLD_REPO:-$HOME/projects/241-apps}
old_ref=${OLD_REF:-deploy-2026-12-16-5511faf}
real=${SERVER_TEST_REAL:-}
id=move-server-$$
work=$(mktemp -d)
author=(-c user.name=test -c user.email=test@example.test)

finish() {
  docker rm -fv "$id" >/dev/null 2>&1 || true
  docker image ls --format '{{.Repository}}:{{.Tag}}' "$id/*" | xargs -r docker image rm >/dev/null 2>&1 || true
  rm -rf "$work"
}
trap finish EXIT

fail() {
  echo "FAIL: $1" >&2
  tail -25 "$work/out" >&2
  exit 1
}

same() {
  [[ $1 == "$2" ]] || fail "$3: expected '$2', found '$1'"
}

server() {
  docker exec -i -w /opt/241-apps -e MOVE_DATABASES "$id" "$@"
}

passes() {
  echo "$SECONDS s: $1" >&2
  server infra/move/move.sh "$@" >"$work/out" 2>&1 || fail "$1 should pass"
}

has() {
  grep -qF -- "$1" "$work/out" || fail "the output has no: $1"
}

site() {
  server curl -sk --resolve "$domain:443:127.0.0.1" -o /dev/null -w '%{http_code}' "https://$domain/$1" "${@:2}"
}

page() {
  server curl -sk --resolve "$domain:443:127.0.0.1" "https://$domain/"
}

build() {
  docker build -q -f "$1" -t "$id/$2" "${@:3}" >/dev/null
}

images() {
  local service port
  build infra/gateway/Dockerfile gateway .
  build "$here/server/Dockerfile" web --target stand-in "$work/context"
  while read -r service port; do
    build "$here/server/Dockerfile" "$service" --target stand-in --build-arg "PORT=$port" "$work/context"
  done < <(sed -nE 's/^ +server ([a-z]+-service):([0-9]+) .*/\1 \2/p' infra/gateway/nginx.conf | sort -u)
}

cd "$root"
domain=$(python3 -c 'import json; print(json.load(open("infra/hosts.json"))["domain"])')
mkdir "$work/context" "$work/old"
git ls-files -z --cached --others --exclude-standard 'services/*/migrations/*' infra/move/tests/server | xargs -0 cp --parents -t "$work/context"
images &
build "$here/server/Dockerfile" server --target server "$work/context"
wait $!

docker run -d --name "$id" --privileged "$id/server" >/dev/null
git clone -q . "$work/origin"
git ls-files -z --modified --others --exclude-standard | xargs -0r cp --parents -t "$work/origin"
git -C "$work/origin" checkout -q -B main
git -C "$work/origin" add -A
git -C "$work/origin" "${author[@]}" commit -q --allow-empty -m "the working tree"
git -C "$old_repo" archive "$old_ref" infra services contracts | tar -x -C "$work/old"
docker cp -q "$work/origin" "$id:/srv/origin"
docker cp -q "$work/old" "$id:/srv/241-apps"
docker exec "$id" timeout 60 bash -c 'until docker info >/dev/null 2>&1; do sleep 0.5; done'
docker image ls --format '{{.Repository}}' "$id/*" | grep -v /server | xargs docker save ${real:+"$real"} | docker exec -i "$id" docker load >/dev/null
docker exec "$id" /setup.sh "$id" "$real" >"$work/out" 2>&1 || fail "the setup of the server"
same "$(server stat -c '%a %U:%G' /etc/241-apps/services /etc/241-apps/services/identity-service.env | paste -sd,)" \
  "750 root:deploy,640 root:deploy" "modes of the settings"

passes check
has "The check found no problem."
MOVE_DATABASES="identity hr" passes trial
same "$(grep -c 's, the service answers' "$work/out")" 2 "services that answer in the trial"
same "$(page)" "page of the old system" "page before the move"

passes close
link=$(grep -oE 'kunci=[0-9a-f]+' "$work/out")
same "$(site '')" 503 "site after close"
passes copy
same "$(grep -c ' ok$' "$work/out")" 12 "databases that are ok"
passes start
same "$(site '')" 503 "site after start"
same "$(site "pemeliharaan/masuk?$link" -c /tmp/jar)" 302 "tester link"
same "$(site '' -b /tmp/jar)" 200 "site for a tester"

passes back <<<kembali
same "$(page)" "page of the old system" "page after back"
passes status
has "state: ready"

passes close
passes copy
passes start
passes open <<<buka
same "$(page)" "page of the new system" "page after open"

same "$(server find . ! -user deploy)" "" "files in the code folder that deploy cannot change"
docker exec -i -u deploy -w /srv/origin "$id" bash -e <<END
git rm -rq infra/move
git ${author[*]} commit -qm "remove the move"
END
next=$(docker exec -u deploy "$id" git -C /srv/origin rev-parse HEAD)
echo "$SECONDS s: the next deploy" >&2
server sudo -u deploy env "SSH_ORIGINAL_COMMAND=$next" infra/scripts/deploy-entry.sh >"$work/out" 2>&1 || fail "the next deploy by deploy"
same "$(server sudo -u deploy git rev-parse refs/deploy/current)" "$next" "commit that runs"
! server test -e infra/move || fail "infra/move is still there"
echo "server_test passed in $SECONDS s"
