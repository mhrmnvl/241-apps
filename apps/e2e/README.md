# e2e

## Purpose

Browser tests that use the web apps the way a person does: sign in, open every menu, fill in forms. They run in Google Chrome against the [dev site](../../docs/guides/dev-site.md), with one account per staff role.

## Run

```bash
E2E_ADMIN_PASSWORD=<password of the account admin> bun run accounts
bun run test
bun run test tests/records.spec.ts
bunx playwright show-report
```

`accounts` is needed once. It signs in as `admin` of the dev site, makes one account per role (`e2e.<role>`), sets a new password and writes it to `.env.e2e`. That file is never committed. Run it again after a new role was added to the catalog.

## What is covered

| File              | Checks                                                                                                                |
| ----------------- | --------------------------------------------------------------------------------------------------------------------- |
| `menus.spec.ts`   | Every role, every app in its launcher, every menu link: the page opens, no request is refused or fails, no error text |
| `records.spec.ts` | Add, change and delete one record in nine apps                                                                        |
| `sign-in.spec.ts` | Wrong password, sign in, sign out, an app outside the role                                                            |
| `public.spec.ts`  | Portal, admission and games without an account                                                                        |
| The other files   | One flow each: admission wave, exam period, assessment task, extra position, role, school profile                     |

## Good to know

- `src/site.ts` refuses every host that does not start with `dev-`, so a test cannot reach production.
- A test removes what it made. After a failed run a record with `Uji` and a code can stay behind; delete it in the app.
- An exam period cannot be deleted in the app, so `exam-periods.spec.ts` keeps one named `Istiqra Uji` and renames it in every run.
- `school.spec.ts` fills in the school profile. Without it the finance reports and the class pages of assessment stay empty.
- They are not part of the [full gate](../../docs/standards/testing.md#full-gate), because they need a deployed version. Run them after a deploy to the dev site.
- `.auth/`, `test-results/` and `playwright-report/` hold sessions. They stay out of Git.
