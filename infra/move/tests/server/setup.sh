#!/usr/bin/env bash
set -euo pipefail

images=$1
real=$2
old=/srv/241-apps
code=/opt/241-apps
hba=/etc/postgresql/16/main/pg_hba.conf
databases=(identity academic student hr presence inventory portal admission assessment exam finance correspondence)
password='made-up@pass'
as_app="env PGHOST=127.0.0.1 PGUSER=mts241 PGPASSWORD=$password"

useradd -m -G docker -s /bin/bash deploy
chown -R deploy:deploy /srv/origin "$old"
install -d -m 755 /etc/241-apps
install -d -o deploy -g deploy "$code"
sudo -u deploy git clone -q /srv/origin "$code"
cd "$code"

docker network create --subnet 172.30.0.0/16 241-apps >/dev/null
docker network create rdm41_default >/dev/null
echo "listen_addresses = 'localhost,172.30.0.1'" >>/etc/postgresql/16/main/postgresql.conf
echo "host $(tr ' ' , <<<"postgres ${databases[*]}") mts241 172.30.0.0/16 scram-sha-256" >>"$hba"
pg_ctlcluster 16 main start
sudo -u postgres psql -Xqc "CREATE ROLE mts241 LOGIN CREATEDB PASSWORD '$password'"

fill() {
  sudo -u postgres createdb -O mts241 -T template0 "$1"
  sudo -u postgres createdb -O mts241 -T template0 "$1_model"
  python3 -B infra/move/samples.py "$1" --old "$old/services" --new services --pg "$as_app"
  sudo -u postgres dropdb "$1_model"
}
for db in "${databases[@]}"; do
  fill "$db" &
done
while (($(jobs -p | wc -l) > 0)); do wait -n; done

install -d -o deploy -g deploy -m 700 "$old/infra/compose/env"
ports=$(python3 -c 'import json, sys
print(json.dumps({n: s["upstream"].split(":")[1] for n, s in json.load(open(sys.argv[1]))["services"].items()}))' "$old/infra/deployment/lock.json")
export PROV_DB_USER=mts241 PROV_DB_PASSWORD=$password PROV_DB_HOST=172.30.0.1 PROV_JWT_SECRET=made-up-login-secret-made-up-secret
export PROV_TOKEN=made-up-token-made-up-token-made-up PROV_ADMIN_PASSWORD=made-up PROV_EXAM_ACCESS_SECRET=made-up-exam-secret-made-up-secret
export PROV_S3_KEY=made-up PROV_S3_SECRET=made-up PROV_S3_ENDPOINT=http://172.30.0.1:9000 PROV_BUCKET=241-apps
export PROV_GOOGLE_ID=made-up PROV_GOOGLE_SECRET=made-up PROV_LOCK=$old/infra/deployment/lock.json
for db in "${databases[@]}"; do
  file="$old/infra/compose/env/$db-service.env"
  python3 "$old/infra/scripts/provision-env.py" "$old/services/$db-service/.env.example" "$file" "$db" "$ports"
  [[ $db != assessment ]] || printf 'RDM_BASE_URL=http://rdm.test\nRDM_CREDENTIAL_KEY=%s\n' "$(openssl rand -base64 32)" >>"$file"
  chown deploy:deploy "$file"
done
mail=RESEND_API_KEY,RESEND_FROM_EMAIL
infra/scripts/write-env.py --old "$old/infra/compose/env" --new /etc/241-apps/services --without "$mail"
printf 'RESEND_API_KEY=made-up\nRESEND_FROM_EMAIL=sekolah@school.test\n' >>/etc/241-apps/services/identity-service.env

install -d /etc/ssl/cloudflare
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj /CN=school.test -keyout /etc/ssl/cloudflare/origin.key -out /etc/ssl/cloudflare/origin.pem 2>/dev/null
printf 'allow 127.0.0.1;\ndeny all;\n' >/etc/nginx/snippets/cloudflare-only.conf
cat >/etc/nginx/sites-available/241-apps <<'CONF'
server {
    listen 443 ssl http2;
    ssl_certificate     /etc/ssl/cloudflare/origin.pem;
    ssl_certificate_key /etc/ssl/cloudflare/origin.key;
    include snippets/cloudflare-only.conf;
    location / {
        proxy_pass http://127.0.0.1:8082;
    }
}
CONF
ln -s ../sites-available/241-apps /etc/nginx/sites-enabled/241-apps
nginx

install -d -m 700 /var/backups/241-apps
install -d /usr/local/lib/241-apps
cp -r infra/backup /usr/local/lib/241-apps/
cp infra/backup/systemd/241-apps-backup.* /etc/systemd/system/
age-keygen -o /root/age.key 2>/dev/null
cat >/etc/241-apps/backup.env <<CONF
BACKUP_AGE_RECIPIENT=$(age-keygen -y /root/age.key)
BACKUP_DATABASES="${databases[*]}"
BACKUP_RCLONE_REMOTE=/srv/offsite
BACKUP_AS_POSTGRES="runuser -u postgres --"
TZ=Asia/Jakarta
CONF
chmod 600 /etc/241-apps/backup.env

cat >/srv/old.yaml <<'CONF'
name: 241-apps
x-container: &container
  image: stand-in/old
  networks: [default]
services:
  gateway:
    <<: *container
    command: [old]
    environment: {PORT: 8080}
    healthcheck: {test: ['CMD', 'wget', '-qO', '/dev/null', 'http://127.0.0.1:8080/health/identity'], interval: 2s}
    ports: ['127.0.0.1:8082:8080']
  identity-service:
    <<: *container
  hr-web:
    <<: *container
networks:
  default:
    name: 241-apps
    external: true
CONF
docker tag "$images/web" stand-in/old
sudo -u deploy infra/scripts/image-tags.sh | tee /tmp/tags >/dev/null
docker compose --env-file /tmp/tags -f infra/compose/compose.yaml config --images | while read -r image; do
  name=${image##*/}
  name=${name%:*}
  case $name in
    identity-service) docker tag "${real:-$images/$name}" "$image" ;;
    *-web) docker tag "$images/web" "$image" ;;
    *) docker tag "$images/$name" "$image" ;;
  esac
done
docker compose -f /srv/old.yaml up -d --wait
infra/host/install-site.sh
