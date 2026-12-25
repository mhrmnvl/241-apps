# Moving production from NestJS to Rust

This folder is needed once and is deleted after the old system is gone. It copies the 12 databases, checks every row, and can go back until the new system is opened.

Run it only from the commit that production runs. The tool calls the employee service by its old name `hr`, and this commit no longer has a service with that name.

The data were moved with the migrations up to `LAST_MIGRATION` in `compare_schemas.py`. Later migrations run after the move, as part of a normal deploy, and the tests here stop at the same number. The run with the real identity program was tested at the commit that moved the data, because a program always runs its own newest migrations. To move again, use the images of the commit that moved the data, then deploy the newer commit.

| File | Use |
|---|---|
| `move.sh` | the day: `status`, `check`, `trial`, `close`, `copy`, `start`, `open`, `back` |
| `copy_db.py` | copies and compares one database; `move.sh` calls it |
| `rules.json`, `queries/`, `after/`, `totals/` | decided differences, rows that stop the copy, counters, totals |
| `rehearse.sh` | old and new system on one laptop, without a way out to the internet |
| `compare_answers.py`, `samples.json`, `accepted.json` | same question to both systems, same answer |
| `open_rapors.py` | opens every published rapor in the new system |
| `count_invalid_fields.py` | how many saved NIK, NISN, NPSN, postal codes, phones and emails the field rules would refuse |
| `compare_schemas.py` | makes `queries/` again after a new migration |

Output, logs and reports hold table names, ids and counts, never the content of a row. Passwords are read from the settings files and never appear in a command.

## Rehearsal 1, on the laptop

Needs the old repository in `~/projects/241-apps`, one backup folder and its age key. The folder of the rehearsal is `~/241-rehearsal` (`REHEARSAL_DIR`), with mode 700.

```bash
infra/move/rehearse.sh restore <backup folder> <age key file>
infra/move/rehearse.sh accounts
infra/move/rehearse.sh up-old
infra/move/rehearse.sh up-new
```

- `samples` instead of `restore` fills the databases with made-up rows.
- `up-new` copies each database to `<name>_rust` first and shows the table of all copies. Every line must say `ok` and 0 differences. The lines below a database name what stayed behind, what was added and what needs a person. It needs the images of the new system (`IMAGE_PREFIX`).
- `accounts` chooses one account for each of five roles and gives them the same throwaway password, only in the rehearsal. It prints the roles; logins and password are in `~/241-rehearsal/accounts.json`.
- Files are not part of the database backup. Endpoints that send a file fail on both sides until the offsite copy of the bucket is in `rehearsal-files`. Never use the production bucket.

Compare the answers:

```bash
R=~/241-rehearsal
token() { sed -n 's/^PROVISIONING_SERVICE_TOKEN=//p' "$R/$1-env/identity-service.env" | tr -d "\"'"; }
export OLD_SERVICE_TOKEN=$(token old) NEW_SERVICE_TOKEN=$(token new)
python3 infra/move/compare_answers.py --accounts $R/accounts.json --out $R/answers.json \
  --old-contracts $R/old/contracts --new-contracts contracts \
  --old 'http://127.0.0.1:8090/old/{service}/{port}' --new 'http://127.0.0.1:8090/new/{service}/{port}' \
  --pg 'docker exec -i -e PGUSER=mts241 rehearsal-postgres'
```

- `--only finance` asks one service. `--show 'finance /accounts'` prints the first difference with its content; this is the only command that shows content.
- Exit code 0 means no difference, not that everything was compared. Read these lists, which are printed and also in the result:
  - `failed on both sides`: the same error on both sides.
  - `nobody got an answer with content`: every role was refused, got 404 or an error. Equal refusals count as `refused`; only their status is compared.
  - `empty on both sides`: both systems answered with an empty list, so nothing shows that the rows arrive.
  - `notAsked`, only in the result: endpoints without a value to ask with.
- `accepted` differences are listed in `accepted.json`, each with the kind of difference (`class`) and a reason. Another kind on the same path is still a difference.
- For PDF, Excel and pictures only the type is compared, and that the file is not empty.
- With the old address on both sides and `--old-twice` the result must be 0 differences. Do this first.

Open every published rapor:

```bash
python3 infra/move/open_rapors.py --accounts $R/accounts.json --new 'http://127.0.0.1:8090/new/{service}/{port}' \
  --pg 'docker exec -i -e PGUSER=mts241 rehearsal-postgres'
```

It asks the print of each class and semester that has a published rapor. It must say that all of them were opened and that `0 answers are not 200`. Otherwise it names the ids of the class and the semester.

Then `measure` for the memory limits and `browser` for the test list below. `down` stops everything and removes the folder and the databases after you type the name of the folder. It does not know the backup folder and the age key that you gave to `restore`: remove both from the laptop yourself after the move.

## Rehearsal 2, on the laptop

`move.sh` from `check` to `open`, with `back` in between, on real rows and with the real images. This is still to do; it needs the images of all services.

The same day with made-up rows runs without them:

```bash
infra/move/tests/server_test.sh
```

It builds a container that is set up like the server, with its own Docker, PostgreSQL 16, nginx, the user `deploy` and the steps of `docs/guides/server.md`. There it runs the real scripts of `infra/move`, `infra/scripts`, `infra/host` and `infra/backup` as root: the whole day, back once, the day again until `open`, and then the next deploy as `deploy`. Stand-ins are the images of the services and web apps, the old containers, `systemctl`, the offsite copy (a local folder), Cloudflare and the certificate. `SERVER_TEST_REAL=<image>` uses a real identity image instead of its stand-in. The container is privileged, so run it only on a laptop. It needs about 3 GB of disk and 5 to 10 minutes.

## Before the day

1. All conditions of the design are met, and `main` holds the last migrations. Make the queries again and look at the difference: `python3 infra/move/compare_schemas.py --write-queries infra/move/queries`.
2. Put the commit that goes live in `/opt/241-apps`. Use Git there only as `deploy`; for root Git refuses the folder. `move.sh` runs as root and starts `image-tags.sh` and `deploy.sh` as the owner of the folder by itself.

```bash
sudo -u deploy git -C /opt/241-apps fetch --prune origin
sudo -u deploy git -C /opt/241-apps checkout --detach <commit>
```

3. Write the settings files, see `docs/guides/server.md`. Mail is optional: without `RESEND_API_KEY` and `RESEND_FROM_EMAIL` the system runs, but sends no mail for a forgotten password, the same as the old system. Add both lines to `/etc/241-apps/services/identity-service.env` when the key is there.
4. As root, inside `tmux`, in `/opt/241-apps`:

```bash
infra/move/move.sh status
infra/move/move.sh check
```

`status` says `state: ready`. `check` changes nothing. It looks at settings, images, disk space and the rows that the new system would refuse, and ends with `The check found no problem.` Otherwise it names table, reason and ids. These rows are corrected in the old apps, amounts by the treasurer. Run it as early as possible and once more after the last correction.

Also read these lines of `check`; they do not stop it:

- `note:` names rows that are copied but need a person, for example an account with a password that the new system does not know.
- `last backup:` shows what `241-apps-backup.service` runs. It must be `/usr/local/lib/241-apps/backup/backup.sh`. The old system has a service with the same name that runs `/usr/local/sbin/241-apps-backup`, without encryption and without an offsite copy. Install the new service first; `copy` stops otherwise.

5. In the evening, with the old system running: `infra/move/move.sh trial`. It copies one database after the other to `<name>_trial`, starts the new service on it, asks `/health` and drops the copy. The table at the end shows the seconds for each database. Each new service listens on a random port of the server for some seconds, so the firewall must be closed for all other ports.

## The day

As root, inside `tmux`, in `/opt/241-apps`. `move.sh status` shows the state and the next step at any time. Every command refuses to run in the wrong state, and only one runs at a time.

| Step | Command | Expected |
|---|---|---|
| 1 | `infra/move/move.sh check` | `The check found no problem.` |
| 2 | `infra/move/move.sh close` | the maintenance page is on, `closed: <n> containers stopped` |
| 3 | `infra/move/move.sh copy` | last backup, totals, renamed databases, then a table with 12 lines `ok` and 0 differences, `copy finished` |
| 4 | `infra/move/move.sh start` | the new system runs behind the maintenance page |
| 5 | the test list below | with the tester link that `close` printed |
| 6 | `infra/move/move.sh open`, type `buka` | the maintenance page is off, the old containers are removed |

**Stop rule:** one difference, or one line that is not `ok`, means going back. Nobody corrects rows in the new database.

- `copy` first looks for open connections, then takes the backup with `systemctl start 241-apps-backup.service`. It goes on only when the folder of the day holds a new `<name>.dump.age` for each of the 12 databases. The same backup copies the bucket offsite when `BACKUP_S3_SOURCE` is set in `/etc/241-apps/backup.env`; look at that before the day. On a Sunday this also runs the restore test and takes longer.
- When the connection breaks, open `tmux` again and run `copy` again. It continues after the last database that is `ok`.
- `STOPPED` has the reason in the lines below it. Write it down before going back.
- `Still connected` names the program that holds a connection. Stop that program and run `copy` again. Nothing was renamed.
- The totals from before the copy are in `/var/backups/241-apps/move/totals/`, the reports in `/var/backups/241-apps/move/reports/`.

**Noval decides between `open` and `back`.** At least one hour of the closed time must be left for going back.

### Going back, until `open`

```bash
infra/move/move.sh back
```

Type `kembali`. It stops the new system, names the new databases `<name>_failed_<time>`, gives the old ones their names again, starts the old containers, waits until they are healthy and answer through the old gateway, and switches the page off. When it stops halfway, run it again. Do not switch the page off by hand.

`back` restores the databases only. It does not bring back a file that the new system replaced or deleted in the bucket, a score that was sent to RDM, or a mail. That is why the test list creates new records only. A lost file comes back from the offsite copy of the bucket, so that copy must be from after `close`. The backup of `copy` makes it, see above.

### After `open`

There is no way back with this script. Problems are fixed forward. When data is damaged: `infra/host/maintenance.sh on`, keep both sides, list the rows created since the opening, and decide with Noval.

1. Switch the deploy key to the new `deploy-entry.sh` in `/home/deploy/.ssh/authorized_keys`.
2. Tag the commit.
3. Watch errors, memory and logins for the rest of the day.
4. The next morning: `journalctl -u 241-apps-backup.service` and the folder of the day in `/var/backups/241-apps`.

The old databases stay as `<name>_nest` for at least 4 weeks. They are dropped one by one, each after a last encrypted dump offsite and Noval's yes.

## Test list for Noval

The new system works on the real bucket, the real RDM and the real mail service. Until `open`:

- Use only new records made for this test. Do not replace or delete a file, a photo or a proof that exists.
- Do not send scores to RDM. Send mail only to your own address.

- [ ] Log in as each role: super admin, operator, teacher, homeroom teacher, student. Everybody has to log in again once.
- [ ] Open a published rapor and print it. The grades are the same as before.
- [ ] Make a new assessment item, enter a score and read it again. Delete the item after `open`.
- [ ] Open the attendance recap of a class.
- [ ] Compare the finance dashboard with the written totals of finance.
- [ ] Open the list of PPDB applicants and one applicant.
- [ ] Upload a file larger than 6 MB to a new record, not in place of another file.
- [ ] Open a file from before the move.
- [ ] Test the RDM connection, without sending a score.
- [ ] Ask for a password reset mail for your own account and open the link.
- [ ] Reload a page inside each app.
