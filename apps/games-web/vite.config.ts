import path from 'node:path'
import { defineConfig } from 'vite'
import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig(({ mode }) => ({
  optimizeDeps: {
    exclude: ['@mts241alikhlash/ui'],
  },
  server: {
    port: 5186,
  },
  plugins: [vue(), tailwindcss()],
  resolve: {
    tsconfigPaths: true,
    dedupe: ['vue', 'vue-router'],
    alias: [
      { find: '@', replacement: path.resolve(import.meta.dirname, './src') },
    ],
  },
  build: {
    target: ['chrome107', 'edge107', 'firefox104', 'safari16'],
    outDir: mode === 'development' ? 'dist-dev' : 'dist',
    assetsDir: '_app',
  },
}))
