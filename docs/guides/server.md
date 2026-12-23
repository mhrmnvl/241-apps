# Server

How the server is set up and looked after. Addresses, user names and keys are in the owner's notes, not here.

| What | Where |
| --- | --- |
| Code | `/opt/241-apps`, a clone of this repository, changed only by a deploy |
| Settings of the services | `/etc/241-apps/services/<name>-service.env`, mode 640 |
| Maintenance switch | `/etc/241-apps/maintenance.on` |
| Site in the host nginx | `/etc/nginx/sites-available/241-apps`, made by `infra/host/install-site.sh` |
| Containers | Compose project `241-apps-platform`, from `infra/compose/compose.yaml` |
| Gateway | `127.0.0.1:8082`, the only published port |

The code folder belongs to `deploy`. Run Git, `image-tags.sh` and `deploy.sh` there only as `deploy` (`sudo -iu deploy`), never as root: Git refuses the folder for root, and files that root leaves in it stop the next deploy. The scripts that need root, `write-env.py` and those in `infra/host`, do not use Git.

A request passes Cloudflare, the host nginx, the gateway container, and then a service or web container.

## First setup

The server needs Docker with Compose, git, Python 3.8 or newer, nginx with a site that has the certificates, and PostgreSQL. Run these steps in this order.

1. **Folders and user.** Create the user `deploy` in the groups `deploy` and `docker`. Then:

   ```bash
   sudo install -d -m 755 /etc/241-apps
   sudo install -d -o deploy -g deploy /opt/241-apps
   sudo -u deploy git clone <address of this repository> /opt/241-apps
   cd /opt/241-apps
   ```

2. **Networks.** The containers join the networks `241-apps` and `rdm41_default`. `docker network inspect 241-apps rdm41_default` must find both. The second one belongs to RDM.

3. **Databases.** One per service, with the name of the service, for the user in `DATABASE_URL`. `pg_hba.conf` must let that user in from the network `241-apps`.

4. **Settings.** Look at the result first, then write it:

   ```bash
   sudo infra/scripts/write-env.py --old <folder with the old settings> --new /etc/241-apps/services --check
   sudo infra/scripts/write-env.py --old <folder with the old settings> --new /etc/241-apps/services
   ```

   The script prints names and never a value. `MISSING` means that nothing is written until the old file has the value, or `--without <NAME>` says that production does not use it. A value with a `$` or a backslash must be between single quotes.

5. **Host site.** The certificate paths and the Cloudflare rule come from the present site:

   ```bash
   sudo infra/host/install-site.sh --dry-run
   sudo infra/host/install-site.sh
   ```

   The firewall should let only Cloudflare reach ports 80 and 443. The login limit trusts the visitor address that Cloudflare sends.

   The previous site is kept in `/var/backups/241-apps/nginx-previous/`. If nginx refuses the new site, the old one is put back.

6. **Images.** Pull them before the day, because this takes the longest:

   ```bash
   sudo -iu deploy
   cd /opt/241-apps
   infra/scripts/image-tags.sh > /tmp/image-tags
   docker compose --env-file /tmp/image-tags -f infra/compose/compose.yaml pull --policy missing
   exit
   ```

7. **Deploy key.** In `authorized_keys` of the user `deploy`, the key may run one command:

   ```text
   restrict,command="/opt/241-apps/infra/scripts/deploy-entry.sh" <public key>
   ```

8. **Backups and monitoring.** See [backup and restore](backup-restore.md), [logging](logging.md) and [monitoring](monitoring.md).

Then [deploy](deploy.md). A second set of containers for trying things out is the [dev site](dev-site.md).

## Maintenance switch

```bash
sudo /opt/241-apps/infra/host/maintenance.sh on "pukul 12.00 WIB"
sudo /opt/241-apps/infra/host/maintenance.sh status
sudo /opt/241-apps/infra/host/maintenance.sh off
```

While it is on, every address answers 503 with an Indonesian page. The time is optional. `on` and `status` print a link for testers: a browser that opens it sees the site as usual until `off` or the next `on`. Send the link only to testers.

The containers keep running, and scheduled jobs too. The switch only closes the door for visitors.

## Change a setting

1. Edit the file in `/etc/241-apps/services`. Put a value with a space, `#`, `$` or a backslash between single quotes.
2. [Check the settings](#check-the-settings).
3. Start **Deploy** for the commit that runs now. Only containers whose settings changed start again.

After a change in a `.env.example`, `infra/hosts.json` or the port of a service, run `write-env.py` again without `--old`. It keeps secrets and values set by hand:

```bash
sudo /opt/241-apps/infra/scripts/write-env.py --new /etc/241-apps/services --check
sudo /opt/241-apps/infra/scripts/write-env.py --new /etc/241-apps/services
```

A name that no service reads any more is shown as `dropped` and removed.

### Check the settings

A deploy stops when a settings file has a mistake, such as a missing quote. It does not show the message of Compose, because that message can hold a part of a secret. Read it on the server:

```bash
sudo -iu deploy
cd /opt/241-apps
infra/scripts/image-tags.sh > /tmp/image-tags
docker compose --env-file /tmp/image-tags -f infra/compose/compose.yaml config --quiet
exit
```

No output means that all files can be read.

## Change a secret

| Secret | How | What it breaks |
| --- | --- | --- |
| `JWT_SECRET` | Delete the line in `identity-service.env`, run `write-env.py`, deploy | Everybody logs in again |
| `PROVISIONING_SERVICE_TOKEN` | Delete the line in all files, run `write-env.py`, deploy | Services refuse each other for some seconds, until all have started again |
| Database password in `DATABASE_URL` | Change it in PostgreSQL and in all files, deploy. Write special characters URL-encoded | New connections fail between the two steps |
| `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY` | Create the new key, change all files that have it, deploy, then remove the old key | Nothing, if the old key stays until the end |
| `RDM_CREDENTIAL_KEY` | Change it in `assessment-service.env`, deploy | The saved RDM accounts cannot be read and must be entered again |
| `EXAM_ACCESS_CODE_SECRET` | Change it in `exam-service.env`, deploy | Access codes of open exams stop working. Do it when no exam is open |
| `GOOGLE_CLIENT_SECRET` | Create a second secret at Google, change `identity-service.env`, deploy, then remove the first | Nothing |
| `RESEND_API_KEY` | Change it in `identity-service.env`, deploy | Nothing |

The folder is closed for other users, so delete a line in all files like this:

```bash
sudo sh -c "sed -i '/^PROVISIONING_SERVICE_TOKEN=/d' /etc/241-apps/services/*.env"
```

## Memory

Each service may use 128 MB, each web app 32 MB and the gateway 64 MB. The limits are in `infra/compose/compose.yaml`. Look at the use with `docker stats --no-stream`. A container that needs more is stopped by the system and started again. `docker inspect --format '{{.RestartCount}}' <name>` shows how often that happened, and `sudo journalctl -k --grep 'out of memory'` shows why.

A password hash needs 19 MB for a moment. Without `MALLOC_MMAP_THRESHOLD_` in `services/Dockerfile` the memory allocator keeps such blocks after use, and a service then reaches its limit after about 20 new accounts. Keep that setting.
