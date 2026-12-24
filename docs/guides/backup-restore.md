# Backup and restore

`infra/backup/backup.sh` dumps every database daily at 01:30 WIB, encrypts each dump with `age`, and copies it offsite. The server holds only the public key. On Sundays it also restores the dumps into scratch databases. Any failure sends a Telegram message.

Local copies are kept for 14 days. Offsite, daily copies are kept for 30 days and monthly copies for 12 months. S3 objects are synced without encryption, so the offsite bucket must be private.

A Telegram message also comes after every run while the offsite bucket holds more than 8 GB (`BACKUP_WARN_GB`), because R2 is free up to 10 GB and Cloudflare has no alert for that on a free plan.

Offsite, every run writes to its own folder, for example `daily/2027-01-03T013000`. A second run on the same day never replaces the first one.

## Keys

Create the key pair on your own computer, never on the server:

```bash
age-keygen -o key.txt
```

Put the `age1...` public key in `BACKUP_AGE_RECIPIENT`. Store `key.txt` offline. Without it no backup can be read.

## Offsite bucket

At Cloudflare R2:

1. Create a private bucket that is used for nothing else.
2. **Settings**, **Bucket lock rules**: add one rule per prefix below. R2 then refuses to delete or replace these files, also when somebody has the key of the server.

   | Prefix              | Days |
   | ------------------- | ---- |
   | `daily/`            | 14   |
   | `objects-versions/` | 14   |
   | `monthly/`          | 330  |

   Do not use more days. A copy that was uploaded late is removed after 17 days, a monthly copy after 335, and a refused removal makes the backup fail. `objects/` gets no rule, because the sync replaces files there; the replaced ones go to `objects-versions/`.

3. **Manage API tokens**: create an account token with **Object Read & Write** for this bucket only. The remote in `rclone.conf` needs `no_check_bucket = true`, because such a token may not look at the bucket itself:

   ```ini
   [offsite]
   type = s3
   provider = Cloudflare
   access_key_id =
   secret_access_key =
   endpoint = https://<account id>.r2.cloudflarestorage.com
   acl = private
   no_check_bucket = true
   no_head = true
   ```

   `no_head` is for rclone 1.60 of Ubuntu 24.04. After an upload it asks R2 for one version of the file, R2 answers 501, and rclone reports a failed copy although the file is complete.

   `BACKUP_RCLONE_REMOTE` is then `offsite:<bucket>`.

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
rclone lsf <remote>/daily
rclone copy <remote>/daily/<YYYY-MM-DDThhmmss> drill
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
