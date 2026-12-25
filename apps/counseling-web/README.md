# counseling-web

## Purpose

BK & Kesantrian: dashboard, the full profile of a student, incidents and tardiness, counseling cases and session notes, letters with their signed scans, gate passes, the activity archive, the student code of conduct and letter settings.

## Rules of this app

- Private attachments (`GET /counseling-attachments/{id}/content`) are read with `useCounselingAttachment`, which also revokes the object URL.
- Session notes are sensitive: read and show them only with `counseling-sessions.read-sensitive`.

## Good to know

- `SignerRoleSlot` holds `'PRINCIPAL'` and `'COUNSELOR'`. These name the place of a signature on a letter, not the role of a user.
