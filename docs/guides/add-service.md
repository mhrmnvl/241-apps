# Add a Service

1. Create `services/<name>-service/` inheriting workspace metadata and lints (`version.workspace`, `edition.workspace`, `[lints] workspace = true`).
2. Add the member to root `Cargo.toml`.
3. Follow `docs/standards/backend.md`: Modular Vertical Slice (`modules/<domain>/{mod,domain,repo,use_cases,http}`), narrow lookup ports under `src/platform/`, forward-only SQL in `migrations/`.
4. Expose `--migrate` and `--healthcheck` flags in `src/main.rs` and `src/bin/emit_openapi.rs` writing `contracts/<name>/openapi.json`.
5. Write `.env.example` with a free `PORT`. Give the service its paths in `packages/vite-config/service-routes.js` and add its name to `notLive.services` in `infra/hosts.json`. It needs no Dockerfile: `services/Dockerfile` builds every service.
6. Write unit tests, `#[sqlx::test]` repository tests, and full-router `wiremock` E2E tests.
7. Verify `bash scripts/gate.sh` passes with zero warnings and zero guardrail violations, and `bash infra/tests/run.sh` passes.

## Go live

A service that is not live has no image, no container and no route in production.

1. On the server, create an empty database with the name of the service and let its user in through `pg_hba.conf`.
2. In `infra/hosts.json`, take the service out of `notLive.services`. If it has its own web app, take the app out of `notLive.apps` and give it an address in `apps`. That address also needs a DNS record at Cloudflare.
3. Add the service, and the app if there is one, to `infra/compose/compose.yaml`, in the same form as the others.
4. Run `bun infra/gateway/generate.js`, then `bash infra/tests/run.sh`. The tests name everything that is still missing.
5. On the server, write the settings. This does not touch the running containers:

   ```bash
   sudo -u deploy git -C /opt/241-apps fetch origin
   sudo -u deploy git -C /opt/241-apps checkout --detach <commit>
   sudo /opt/241-apps/infra/scripts/write-env.py --old <folder> --new /etc/241-apps/services --check
   sudo /opt/241-apps/infra/scripts/write-env.py --old <folder> --new /etc/241-apps/services
   ```

   `<folder>` holds one file `<name>-service.env` that you type yourself, with `DATABASE_URL` and the other names that `--check` calls `MISSING`. Delete it afterwards. The script runs for all services, because identity must know the address of a new app.
6. If there is a new address, run `infra/host/install-site.sh` on the server.
7. Start a [deploy](deploy.md), but do not approve it yet. GitHub makes a new image package private, and the server has no login for the registry. When the images are built, open the settings of each new package and set it to public. Then approve.
