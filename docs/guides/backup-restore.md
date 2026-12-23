# Backup and restore

`infra/backup/backup.sh` dumps every database daily at 01:30 WIB, encrypts each dump with `age`, and copies it offsite. The server holds only the public key. On Sundays it also restores the dumps into scratch databases. Any failure sends a Telegram message.

Local copies are kept for 14 days. Offsite, daily copies are kept for 30 days and monthly copies for 12 months. S3 objects are synced without encryption, so the offsite bucket must be private.

## Keys

Create the key pair on your own computer, never on the server:

```bash
age-keygen -o key.txt
```

Put the `age1...` public key in `BACKUP_AGE_RECIPIENT`. Store `key.txt` offline. Without it no backup can be read.

## Install

First installation only, on the server, with `age`, `rclone` and the PostgreSQL client installed. On an upgrade, copy only `infra/backup` and the units, because the `backup.env` line would overwrite your settings:

```bash
sudo install -d -m 755 /etc/241-apps
sudo install -d -m 700 /var/backups/241-apps
sudo install -d /usr/local/lib/241-apps
sudo cp -r infra/backup /usr/local/lib/241-apps/
sudo install -m 600 infra/backup/backup.env.example /etc/241-apps/backup.env
sudo rclone config --config /etc/241-apps/rclone.conf
sudo cp infra/backup/systemd/241-apps-backup.* /etc/systemd/system/
```

The folder `/etc/241-apps` has mode 755, because nginx and the deploy user read other files below it. The files keep mode 600 or 640.

Fill in `/etc/241-apps/backup.env`. Set `BACKUP_AS_POSTGRES=runuser -u postgres --` when PostgreSQL uses peer authentication. Keep `BACKUP_ROOT` at `/var/backups/241-apps`, or change `ReadWritePaths` in the service to match.

The unit cannot write to `/etc`, so use a remote with static keys. A remote that refreshes its token, such as Google Drive, also needs its `rclone.conf` in a writable path.

For the NestJS stack, set `BACKUP_DATABASES` to its database names and point `BACKUP_RESTORE_CHECKS` at a file that lists one `database table` pair per line.

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now 241-apps-backup.timer
sudo systemctl start 241-apps-backup.service
journalctl -u 241-apps-backup.service
```

## Restore drill

Run this once after setup and then every 3 months, on a laptop with `rclone`, `age` and PostgreSQL:

```bash
rclone copy <remote>/daily/<YYYY-MM-DD> drill
cd drill
sha256sum -c SHA256SUMS
age -d -i key.txt -o identity.dump identity.dump.age
createdb drill_identity
pg_restore --exit-on-error --no-owner --dbname=drill_identity identity.dump
psql -d drill_identity -c 'SELECT count(*) FROM users'
dropdb drill_identity
cd .. && rm -rf drill
```

## Test

```bash
bash infra/backup/tests/backup_test.sh
bash infra/backup/tests/offsite_test.sh
bash infra/backup/tests/restore_test.sh
```

The tests use `age`, `rclone` and the `pg_dump` inside the development PostgreSQL container. Set `PG_CONTAINER` to use another container.
