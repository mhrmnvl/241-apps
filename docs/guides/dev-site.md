# The dev site

A second set of containers on the same server, for trying a commit of `dev` before it goes to production. The addresses start with `dev-`, for example `dev-academic`; the portal has the main domain in production, so here it is `dev.mts241alikhlash.sch.id`. It has made-up data only, and no mail, RDM or Google login. It is not a gate: a release does not wait for it.

| What                  | Production                         | Dev site                                                              |
| --------------------- | ---------------------------------- | --------------------------------------------------------------------- |
| Code folder           | `/opt/241-apps`                    | `/opt/241-apps-dev`                                                   |
| Repository and branch | `mts241alikhlash/241-apps`, `main` | `mhrmnvl/241-apps`, `dev`                                             |
| Settings              | `/etc/241-apps`                    | `/etc/241-apps-dev`                                                   |
| Compose project       | `241-apps-platform`                | `241-apps-dev`                                                        |
| Gateway               | `127.0.0.1:8082`                   | `127.0.0.1:8083`                                                      |
| Databases             | `academic`                         | `academic_dev`, user `mts241_dev`                                     |
| Only here             | nothing                            | the containers with `profiles: [dev]` in `infra/compose/compose.yaml` |

**The folder name decides.** A clone in a folder named `241-apps-dev` is the dev site; `infra/environment.sh` then loads `infra/dev-site.conf`. Any other folder is production. So never rename the folder, and always use the scripts of the folder you mean.

A dev deploy stops before the first migration when a settings file names a database without `_dev` or a bucket without `-dev`.

## First setup

The server must have run production once, because the certificate comes from its site. Addresses, user names and keys are in the owner's notes.

1. **DNS.** Every name in the field `dev` of `infra/hosts.json` needs a record at Cloudflare, like the ones of production.
2. **Bucket.** Create a bucket with the ending `-dev` and a key that can open only this bucket.
3. **Code and storage settings.**

   ```bash
   sudo install -d -o deploy -g deploy /opt/241-apps-dev
   sudo -u deploy git clone https://github.com/mhrmnvl/241-apps.git /opt/241-apps-dev
   sudo install -d -m 755 /etc/241-apps-dev
   sudo install -m 600 /dev/null /etc/241-apps-dev/storage.env
   sudo nano /etc/241-apps-dev/storage.env
   ```

   The file has `S3_ENDPOINT`, `S3_PUBLIC_ENDPOINT`, `S3_REGION`, `S3_BUCKET`, `S3_ACCESS_KEY_ID` and `S3_SECRET_ACCESS_KEY`.

4. **Databases, networks, memory limit and settings.** The database address is the part `<host>:<port>` of `DATABASE_URL` in production. The script can run again at any time and keeps passwords.

   ```bash
   sudo /opt/241-apps-dev/infra/host/dev-setup.sh <host>:<port>
   docker network inspect -f '{{(index .IPAM.Config 0).Subnet}}' 241-apps-dev
   ```

   `pg_hba.conf` must let `mts241_dev` in from the subnet that the second command prints, and only into its own databases:

   ```text
   host  /^.*_dev$  mts241_dev  <subnet>  scram-sha-256
   ```

   A pattern like this needs PostgreSQL 16. With an older version list the databases by name. Then reload PostgreSQL.

5. **Host site.**

   ```bash
   sudo /opt/241-apps-dev/infra/host/install-site.sh --dry-run
   sudo /opt/241-apps-dev/infra/host/install-site.sh
   ```

6. **Deploy key.** A new key pair, never the one of production. In `authorized_keys` of the user `deploy`:

   ```text
   restrict,command="/opt/241-apps-dev/infra/scripts/deploy-entry.sh" <public key>
   ```

   In the work repository create the environment `dev`, limited to the branch `dev`, with the secrets `DEPLOY_SSH_KEY`, `DEPLOY_HOST`, `DEPLOY_PORT` and `DEPLOY_KNOWN_HOSTS`. If the image packages are private, the user `deploy` must sign in to the registry once.

7. **Deploy, then fill it.** Start **Deploy** in the work repository. When it is green:

   ```bash
   sudo -u deploy /opt/241-apps-dev/infra/host/dev-data.py
   ```

   It makes one school year, three classes with five students each and one account for each role, and prints the passwords once. A second run only gives the account `admin` a new password. When a run stops halfway, drop the databases that end with `_dev`, run `dev-setup.sh` again, deploy and start again.

## Daily use

- **Deploy:** in the work repository open **Actions**, **Deploy**, **Run workflow**. Empty means the newest commit of `dev`. To go back, fill in an older commit id.
- **Stop it**, for example during exams: `docker compose -p 241-apps-dev stop`. It stays off after a restart of the server.
- **Start it again:** `docker compose -p 241-apps-dev start`.
- **Check it in a browser:** after a deploy run the browser tests in [apps/e2e](../../apps/e2e/README.md).
- **After a change in a `.env.example` or `infra/hosts.json`:** run `dev-setup.sh` again, then deploy.

All containers of the dev site together may use 1 GB of memory, and production goes first when both need the processor. Without visitors they use about 100 MB (24 containers, measured on 24 December 2026). The limit is in `infra/host/mts241dev.slice`.

## Remove it

```bash
docker compose -p 241-apps-dev down
sudo rm /etc/nginx/sites-enabled/241-apps-dev
sudo nginx -t && sudo systemctl reload nginx
```

Then drop the databases that end with `_dev`, the user `mts241_dev`, the bucket, the two folders and the deploy key.

## Known limits

Both sites are deployed by the user `deploy`, who may use Docker. So a commit on `dev` runs with the same rights on the server as one on `main`. The pull request and the full gate are the protection.
