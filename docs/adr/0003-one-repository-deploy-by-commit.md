# 0003: One Repository, Deploy by Commit

Replaces [0002](0002-cross-repo-contract-and-release-sync.md).

## Context

Services, web apps, contracts, the gateway and the server files now live in one repository. Under ADR 0002 a change went through a release pull request, an image, a dispatch to another repository and a lock pull request before it could be deployed. That chain existed to keep two repositories in step, and the lock pull request has gone wrong before.

## Decision

- The code goes into a new `mts241alikhlash/241-apps`. The repository of the old system was renamed to `mts241alikhlash/241-apps-nestjs` on 24 December 2026 and keeps its history, secrets and image packages. The new one has its own secrets, deploy key and images under `ghcr.io/mts241alikhlash/241-apps`, so neither can overwrite the other.
- A release is a commit on `main`. There are no release pull requests, no service versions to raise and no lock file.
- The work itself happens in a second repository, `mhrmnvl/241-apps`, on the branch `dev`: pull requests, updates of dependencies and the full gate. The same commit is then pushed to `main` here, so nothing is checked twice, and Deploy refuses a commit that did not pass there. This keeps the Actions page and the branches of the repository that the server uses free of unfinished work.
- Each image is tagged with a key made from the files it is built from (`infra/scripts/image-tags.sh`). GitHub and the server compute the same keys from the same commit.
- The owner starts and approves every deploy. The server receives a commit id and nothing else. It accepts only commits on `main`.
- A deploy gets the tag `deploy-<date>-<commit>`. Going back is a deploy of an older tag.

## Consequences

- One commit says what runs. An image whose files did not change is not built again, and its container does not restart.
- Given up: the lock file fixed image digests in a reviewed pull request. Somebody who can write to the image packages could replace an image under its key. Only the owners of the organization and its workflows can do that, so this is accepted.
- Given up: version numbers and changelogs per service. The apps show no version, so users see no change.
- Migrations are not undone by going back. A migration that removes something must come after the code that stops using it.
- A change in `crates/`, `Cargo.lock` or `packages/` gives every service or every app a new key, and all of them are built and started again.
