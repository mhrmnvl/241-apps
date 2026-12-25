# portal-web

## Purpose

Portal: the public website of the school (news, articles, announcements, agenda, gallery, pages) and the pages to edit it (content, menu, categories, front page sections and school profile).

## Rules of this app

- Keep `<!-- speckit:meta:start -->` and `<!-- speckit:meta:end -->` in `index.html` as they are: `portal-service` writes the preview data for search engines between them.
- Every piece of content goes through `sanitizePortalHtml` or `SafePortalHtml.vue`, with the same rules as `services/portal-service/src/shared/html_sanitizer.rs`.
- The editor packages (`@tiptap/*`, `dompurify`) belong to this app, not to the shared catalog.
