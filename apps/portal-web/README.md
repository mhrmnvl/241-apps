# portal-web

## Purpose

Portal: the public website of the school (news, articles, announcements, agenda, gallery, pages) and the pages to edit it (content, menu, categories, front page sections and school profile).

## Rules of this app

- The title and picture of a shared link (WhatsApp, Facebook, Telegram) do not come from `index.html`: the gateway sends those programs to `portal-service`, which answers with a small page per address.
- Every piece of content goes through `sanitizePortalHtml` or `SafePortalHtml.vue`, with the same rules as `services/portal-service/src/shared/html_sanitizer.rs`.
- The editor packages (`@tiptap/*`, `dompurify`) belong to this app, not to the shared catalog.
