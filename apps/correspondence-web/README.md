# correspondence-web

## Purpose

Persuratan: dashboard, outgoing letters (draft, number reservation, issue, void, external upload, A4 print), incoming letters, dispositions, letter categories and templates (editor and decree form), letterhead and signers.

## Rules of this app

- Private files and scans are read with `parseAs: 'blob'` and `unwrapBlob`; revoke the object URL afterwards.
- Every letter shown in a preview or print goes through `sanitizeLetterHtml` (`DOMPurify`).
- The editor packages (`@tiptap/*`, `dompurify`) belong to this app, not to the shared catalog.

## Good to know

- The font `Amiri` is loaded from `public/fonts/`, so Arabic text prints without a connection.
- A digital signature or stamp is sent only when the person holds `correspondence-letters.sign-digital`.
