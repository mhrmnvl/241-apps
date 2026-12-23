# account-web

Vue 3 + Vite SPA 241 Akun (dev port `5180`, proxy ke `identity-service` port `3000`) di workspace Rust + Bun `241-apps`.

- Baca [README.md](README.md) dan root [AGENTS.md](../../AGENTS.md) sebelum mengubah kode.
- Jalankan `bun run --filter account-web validate` (dan `routes:emit` bila `packages/vite-config/service-routes.js` berubah) sebelum menyatakan selesai.
- Nol komentar kode, nol `axios`/`vee-validate`/`vue-i18n`, nol cabang nama role, batas 220 baris non-kosong per file `src/**/*.{ts,vue}`.
