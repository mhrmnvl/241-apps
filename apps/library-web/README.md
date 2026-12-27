# library-web

## Purpose

Perpustakaan: books and their copies, loans, returns, extensions and losses, fines, the clearance report per class, loan rules, dashboard and the page for borrowers.

## Good to know

- `FormattedNumberInput` with `numeric` gives `0` when emptied; an optional number such as `publishYear` goes through `normalizePublishYear` to become `null`.
- An optional field that was emptied is sent as `null`, so the service clears the column.
- `/me/library/fines` uses the permission `library-loans.read-own`.
- The fines page shows how much was paid in a period. The librarian hands it to the treasurer, who records it in Keuangan as `Pemasukan Lainnya`; no service sends it.
