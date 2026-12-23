# correspondence-web

Vue 3 + Vite SPA Persuratan (dev port `5184`, proxy ke `correspondence-service` port `4400`) di workspace Rust + Bun `241-apps`.

- Baca [README.md](README.md) dan root [AGENTS.md](../../AGENTS.md) sebelum mengubah kode.
- Jalankan `bun run --filter correspondence-web validate` (dan `routes:emit` bila `packages/vite-config/service-routes.js` berubah) sebelum menyatakan selesai.
- Nol komentar kode, nol `axios`/`vee-validate`/`vue-i18n`/`@tanstack/vue-table`, nol cabang nama role, batas 220 baris non-kosong per file `src/**/*.{ts,vue}`.
