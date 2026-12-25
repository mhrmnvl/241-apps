# inventory-web

## Purpose

Inventaris: assets and their units, printed labels, loans and their history, approval in steps and reference data.

## Good to know

- Pages that select over several table pages (`AssetLabelPrintView`, `LoanCreateView`) keep the selection in `usePersistentSelection`.
- The asset list and label page send `includeUnits: false` and read totals from `_count`; `AssetLabelPrintView` loads the units of the selected assets only when it prints.
- An optional field that was emptied is sent as `null` (`blankToNull`), so the service clears the column.
- `allowTransactions`, `building` and `isUsable` of a unit come from `useInventoryMetadata`; without `inventory-reference-data.read` the page works without them.
- A status with a `systemKey` keeps that key and cannot be deleted. A unit in `LOAN_PENDING` or `LOANED` cannot change status or be deleted.
