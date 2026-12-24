# Deploy

A release is one commit on `main` of `mts241alikhlash/241-apps`. Nothing goes live by merging: somebody starts a deploy and the owner approves it.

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
