# finance-web

## Purpose

Keuangan: cash dashboard, daily cash transactions with approval and proof upload, transfers between cash accounts and funds, manual journals and opening balances, funds, accounts, periods and fee packages, bills and arrears, counter payments with receipts, treasurer deposits, student savings, the page `/my-finance`, imports from PPDB and payroll, budgets and their realization, and financial reports with Excel export.

## Rules of this app

- This app talks only to `identity-service` and `finance-service`. Students, classes and applicants come through `/finance-references/*`, so finance roles need no access to other apps.
- Labels in `src/config/menuConfig.ts` stay within 26 characters.

## Good to know

- `/school-units/letterhead` needs a signed-in person but no permission.
- Recaps over several pages use `billsService.listAllForRecap`.
