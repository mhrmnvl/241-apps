# admin-web

Vue 3 + Vite SPA **241 Console** (dev port `5178`, proxy ke `identity-service` :3000, `portal-service` :3600, `inventory-service` :3300) di workspace Rust + Bun `241-apps`.

- Baca [README.md](README.md) dan root [AGENTS.md](../../AGENTS.md) sebelum mengubah kode.
- Jalankan `bun run --filter admin-web validate` (dan `routes:emit` bila `packages/vite-config/service-routes.js` berubah) sebelum menyatakan selesai.
- Nol komentar kode, nol `axios`/`vee-validate`/`vue-i18n`/`@unovis/ts`/`@tanstack/vue-table`, nol cabang nama role (gunakan permission), batas 220 baris non-kosong per file `src/**/*.{ts,vue}`.
