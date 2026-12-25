# correspondence-service

## Purpose

Owns the letters of the school: outgoing letters from draft to issued or voided, letter numbers per category, incoming letters with their agenda number, dispositions to employees, letter categories and templates, letterhead settings and signers.

## Depends on

- Workspace crates: `platform-core`, `service-clients`.
- Other services over HTTP (`x-provisioning-token`): `identity-service`, `employee-service`, `student-service`, `academic-service`, all through the lookups of `service-clients`.
- S3-compatible object storage for scans, signatures and stamps.
- PostgreSQL 16 (its own `correspondence` database).

## Rules of this service

- A letter number comes from `letter_sequence_counters` inside the transaction that reserves or issues the letter. A number that was given out is never used again, also not after the letter is voided.
- An issued letter keeps its own copy of the letterhead, the signer and the text; later changes to the settings do not change it.
- A voided letter keeps its reason, and people see it.
