# exam-web

Vue 3 + Vite SPA Istiqra (dev port `5181`, proxy ke `exam-service` port `4100`, `academic-service` `3200`, `student-service` `3900`, `identity-service` `3000`) di workspace Rust + Bun `241-apps`.

- Baca [README.md](README.md) dan root [AGENTS.md](../../AGENTS.md) sebelum mengubah kode.
- Jalankan `bun run --filter exam-web validate` (dan `routes:emit` bila `packages/vite-config/service-routes.js` berubah) sebelum menyatakan selesai.
- Nol komentar kode, nol `axios`/`vee-validate`/`vue-i18n`/`@unovis/ts`, nol cabang nama role, batas 220 baris non-kosong per file `src/**/*.{ts,vue}`.
