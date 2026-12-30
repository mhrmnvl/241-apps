# portal-web

## Purpose

Portal: the public website of the school (news, articles, announcements, agenda, gallery, pages) and the pages to edit it (content, menu, categories, front page sections and school profile).

## Rules of this app

- The title and picture of a shared link (WhatsApp, Facebook, Telegram) do not come from `index.html`: the gateway sends those programs to `portal-service`, which answers with a small page per address.
- Every piece of content goes through `sanitizePortalHtml` or `SafePortalHtml.vue`, with the same rules as `services/portal-service/src/shared/html_sanitizer.rs`.
- The public pages have their own look: the colors, the sizes and the heading font stand in `src/features/landing/styles/landing-theme.css`, which sets the tokens of the shared theme for those pages. Controls there are the shared components. Everything there is drawn like the pictures in `src/features/landing/assets`: flat tones without outlines or shadows, and each section sets the tones for what stands on it. `landing-shapes.css` holds the shapes, all taken from the arch of the school logo; its numbers are generated, so change the arch and not one point. `landing-buttons.css` holds what a person can press, `landing-tabs.css` holds the bar for a choice between a few views, `landing-frames.css` holds cards, pictures and fields, `landing-page.css` holds the head of the news, agenda, gallery and free pages (`PublicPageHead`), `landing-fills.css` holds the hand-drawn grounds, and `landing-edges.css` holds the wavy edge between two parts and the low one below the hero, the today strip and a dialog head. `LandingHeader` scrolls away with the page; `LandingPill` takes its place and lists the parts that `data/landingSections.ts` names for the open address, so a new part needs an `id` and an entry there. A part gets its edge by standing in `.landing-home-canvas`; add its class to the list of its ground color in `landing-edges.css`, so that two parts of one color get no edge and the line is white below a dark part. `PublicLayout` provides `LABEL_ABOVE_KEY`: labels stand above the fields there, while admin pages keep the floating label. A new part joins the list there instead of getting corners and colors of its own.
- `src/features/landing/assets/gate.svg` is the shape of the school logo with a drawn scene inside. The drawings were made in Figma and then cleaned up by hand, so the files here are the source.
- The front page still shows example content (staff, uniforms, achievements, documents, open questions and more) from `src/features/landing/data/`, and says so beside it. Replace it with the real data of the school before you publish the page.
- `/explore` keeps everything it remembers in the browser of the visitor and sends nothing to a service. Its texts and answers are in `src/features/explore/data/`; let a teacher read a new verse, prayer or Arabic word there before it goes live.
- Prayer times, qibla and Hijri dates come from `usePrayerCalendar`, which asks `portal-service` for the values of Persis. Without an answer the page shows none. Never use `formatHijriDate` of `web-shared` or a formula of our own here.
- `/brochure` prints the live school profile on one A4 page, so there is no brochure file to keep up to date.
- The editor packages (`@tiptap/*`, `dompurify`) belong to this app, not to the shared catalog.
