# Deploy

A release is one commit on `main` of `mts241alikhlash/241-apps`. Nothing goes live by merging: somebody starts a deploy and the owner approves it.

## Once: the service `hr` becomes `employee`

The first release with `employee-service` needs these steps. A deploy without them stops before it changes anything, because `employee-service.env` is missing. Do it when production is open on the new system and nobody works.

Before the day of the release, read these on production and write the answers down. The release changes how they are used:

- the school name, address, phone and e-mail in the letter settings
- the position code of the principal and the employee number (NIP) of the people who sign letters
- saved values that the field rules now refuse: `infra/move/count_invalid_fields.py` counts them and shows none
- roles that the school made itself, because unused permissions are removed
- attendance rows with a `schedule_id`
- the names of the semester types, because the code `ODD` or `EVEN` decides now

1. In Cloudflare add the address `employee` like the present record `hr`. Keep `hr`: it sends visitors to the new address.
2. Push the release to `main` and start **Deploy**, but do not approve the job `deploy` yet. The images are built meanwhile.
3. On the server:

   ```bash
   sudo /opt/241-apps/infra/host/maintenance.sh on
   sudo -u deploy git -C /opt/241-apps fetch origin main
   sudo install -d -m 700 /root/241-apps-next
   sudo -u deploy git -C /opt/241-apps archive FETCH_HEAD infra services | sudo tar -x -C /root/241-apps-next
   sudo /root/241-apps-next/infra/host/rename-hr.sh
   sudo /root/241-apps-next/infra/host/install-site.sh
   ```

4. Make a backup while the site is closed, and read in the log that it ended well:

   ```bash
   sudo systemctl start 241-apps-backup.service
   journalctl -u 241-apps-backup.service -n 20
   ```

   This release also renames columns in almost every database, so after the next step the release before it cannot run any more. Going back then means restoring this backup, see [backup and restore](backup-restore.md).

5. Approve the job `deploy`. When it is green: `sudo /opt/241-apps/infra/host/maintenance.sh off`.
6. A kiosk for attendance opens `employee.mts241alikhlash.sch.id/attendance/kiosk` and is paired again with a new token, because a browser keeps the pairing per address.

`rename-hr.sh` stops the service, renames the database, the settings file and the names in the other settings, and keeps the old settings in `/etc/241-apps/services-before-employee`. It also writes all settings files again, because the names of durations changed and their values now carry a unit, such as `60s`. To go back before the deploy:

```bash
sudo -u postgres psql -c 'ALTER DATABASE employee RENAME TO hr'
sudo rm -r /etc/241-apps/services
sudo mv /etc/241-apps/services-before-employee /etc/241-apps/services
sudo sed -i -E '/^BACKUP_DATABASES=/s/\bemployee\b/hr/' /etc/241-apps/backup.env
sudo -iu deploy /opt/241-apps/infra/scripts/deploy.sh
```

Remove `/root/241-apps-next` and `services-before-employee` when all is well, and this section, `rename-hr.sh` and its test in the next release.

## Two repositories

| Repository | Branch | Holds |
| --- | --- | --- |
| `mhrmnvl/241-apps` | `dev` | All work: branches, pull requests, Dependabot and the [full gate](../standards/testing.md#full-gate). Its Deploy goes to the [dev site](dev-site.md) |
| `mts241alikhlash/241-apps` | `main` | Only commits that are released. Its Actions page shows only Deploy |

On the computer the first one is the remote `origin`, the second one `production`:

```bash
git fetch origin
git push production origin/dev:main
```

Git refuses this when `main` has a commit that is not in `dev`. Never force it.

**An urgent fix** does not wait for the work on `dev`:

1. `git switch -c hotfix/<name> production/main`, fix it, and push the branch to `origin`. A push to `hotfix/...` runs the whole gate.
2. When it passed: `git push production HEAD:main`, then start a deploy.
3. Merge the branch into `dev` with a merge commit in a pull request, on the same day. Otherwise the next release is refused, because `main` has a commit that `dev` does not know.

## Start a deploy

1. In GitHub open **Actions**, then **Deploy**, then **Run workflow**.
2. Leave the branch on `main`. Leave `ref` empty for the newest commit, or fill in a tag or commit id that is on `main`.
3. Read the summary of the job `plan`. It shows the commit and the images that will be built.
4. Approve the job `deploy` when the images are ready.

One deploy runs at a time. A run that waits for approval also holds back the next one, so cancel a run you will not approve.

## What happens

| Step | Where | What it does |
| --- | --- | --- |
| `plan` | GitHub | Turns `ref` into a commit, refuses one that is not on `main` or has no passed full gate in the work repository, and asks the registry which images are missing |
| `services`, `apps` | GitHub | Builds and pushes only the missing images |
| `deploy` | GitHub | Sends the commit id to the server over SSH, nothing else |
| `infra/scripts/deploy-entry.sh` | server | Waits for a running deploy, checks the commit, and checks it out in `/opt/241-apps` |
| `infra/scripts/deploy.sh` | server | Checks free space and port 8082, then pulls, migrates, starts and checks. See below |
| `tag` | GitHub | Adds the tag `deploy-<date>-<first 7 characters of the commit>` |

`deploy.sh` does this in order and stops at the first error:

1. Pull the missing images, 15 minutes at most.
2. Run `--migrate` for each service, identity first. Without a new migration this changes no table.
3. Start the containers whose image or settings changed, and wait until all are healthy.
4. Ask `/health` of every service through the gateway.
5. Write down the commit in `refs/deploy/current` and the one before it in `refs/deploy/previous`.
6. Remove images that belong to neither of those two commits.

The tag of an image is a key made from the files it is built from (`infra/scripts/image-tags.sh`). An image whose files did not change keeps its key, is not built again, and its container keeps running.

## When a deploy fails

The log ends with `failed: <step>` and the state of all containers.

| Failed step | What runs now | What to do |
| --- | --- | --- |
| before `pull` | the old version | The message names the cause: less than 5 GB free, another program on port 8082, changed files in `/opt/241-apps`, or [settings files that cannot be read](server.md#check-the-settings) |
| `pull` | the old version | Start the deploy again. Layers that arrived are kept |
| `migrate <name>` | the old version, with the migrations that passed | Read the message above the failed step. Fix the migration in a new commit |
| `start` | a mix: healthy containers are new | Read the logs of the container that is not healthy, then deploy a fix or go back |
| `health <address>` | the new version | Read the logs of that service, then deploy a fix or go back |

The same deploy can always be started again.

**A lost connection** or a cancelled run does not stop a deploy that has reached the server. It goes on there, but the run shows no result and adds no tag. Read `/opt/241-apps/.git/deploy.log` on the server; it holds the output of the last deploy. Then start the same deploy again. It waits up to 15 minutes for the one that is still running. If the server itself stopped in the middle of `start`, a second try may be needed.

**A pull that hangs** stops by itself after 15 minutes. If it happens twice, pull the image that is named in the log by hand on the server with `docker pull <image>`, and look at the free space with `df -h`. Then start the deploy again.

## Go back

Start **Deploy** with an older tag `deploy-...` as `ref`. The images of the deploy before this one are still on the server, so this is quick. Older images come from the registry.

Going back does not undo migrations. The older code then runs on the newer tables. So a migration that removes or renames something goes in a later release than the code that stops using it. If going back is not possible, close the site with the [maintenance switch](server.md#maintenance-switch) and fix it with a new commit.

Commits of the old NestJS system are refused.

## Read logs

On the server:

```bash
docker ps -a --filter label=com.docker.compose.project=241-apps-platform
docker logs --tail 100 241-apps-platform-identity-service-1
```

[Logging](logging.md) shows how to search the logs of all containers.

## GitHub settings the workflow needs

- An environment `production` with the owner as required reviewer, limited to the branch `main`.
- A rule for `main` that forbids force pushes and deleting. It must allow a direct push of the owner and merge commits, because the commits were checked in the other repository.
- No pull requests of Dependabot: `target-branch` in `.github/dependabot.yml` is `dev`, which exists only in the work repository. If a run called Dependabot Updates still appears here, turn version updates off in the settings.
- The secrets `DEPLOY_SSH_KEY`, `DEPLOY_HOST`, `DEPLOY_PORT` and `DEPLOY_KNOWN_HOSTS`.
- Nothing for the images: they live under `ghcr.io/<owner>/<repository>/<name>`, and the first run of a repository creates its own packages.
