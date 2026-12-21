import path from 'node:path'
import { defineConfig } from 'vite'
import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import {
  HEALTH_ROUTES,
  SERVICE_PREFIXES,
  UNROUTED_PREFIXES,
} from './api-routes.config.ts'

const IDENTITY_URL = process.env.IDENTITY_SERVICE_URL ?? 'http://localhost:3000'
const ACADEMIC_URL = process.env.ACADEMIC_SERVICE_URL ?? 'http://localhost:3200'
const STUDENT_URL = process.env.STUDENT_SERVICE_URL ?? 'http://localhost:3900'
const EXAM_URL = process.env.EXAM_SERVICE_URL ?? 'http://localhost:4100'

const SERVICE_URL = {
  identity: IDENTITY_URL,
  academic: ACADEMIC_URL,
  student: STUDENT_URL,
  exam: EXAM_URL,
} as const

const proxyOptions = {
  changeOrigin: true,
  secure: false,
}

type ProxyTable = Record<string, Record<string, unknown>>

const serviceProxy: ProxyTable = Object.fromEntries(
  Object.entries(SERVICE_PREFIXES).flatMap(([service, prefixes]) =>
    prefixes.map((p) => [
      p,
      {
        target: SERVICE_URL[service as keyof typeof SERVICE_URL],
        ...proxyOptions,
      },
    ]),
  ),
)

const healthProxy: ProxyTable = Object.fromEntries(
  HEALTH_ROUTES.map(({ path: routePath, service }) => [
    routePath,
    {
      target: SERVICE_URL[service],
      ...proxyOptions,
      rewrite: () => '/health',
    },
  ]),
)

const unroutedProxy: ProxyTable = Object.fromEntries(
  UNROUTED_PREFIXES.map((p) => [
    p,
    { target: IDENTITY_URL, ...proxyOptions, bypass: () => false },
  ]),
)

export default defineConfig(({ mode }) => ({
  optimizeDeps: {
    exclude: ['@mts241alikhlash/ui'],
  },
  server: {
    port: 5181,
    proxy: {
      ...healthProxy,
      ...unroutedProxy,
      ...serviceProxy,
    },
  },
  plugins: [vue(), tailwindcss()],
  resolve: {
    tsconfigPaths: true,
    dedupe: ['vue', 'pinia', 'vue-router'],
    alias: [
      { find: '@', replacement: path.resolve(import.meta.dirname, './src') },
    ],
  },
  build: {
    target: ['chrome107', 'edge107', 'firefox104', 'safari16'],
    outDir: mode === 'development' ? 'dist-dev' : 'dist',
    assetsDir: '_app',
    rolldownOptions: {
      output: {
        codeSplitting: {
          groups: [
            {
              name: 'vendor-vue',
              test: /node_modules\/(?:vue|vue-router|pinia|@vue)\//,
            },
            {
              name: 'vendor-ui',
              test: /node_modules\/(?:reka-ui|@lucide\/vue|@floating-ui)\//,
            },
            {
              name: 'vendor-tanstack',
              test: /node_modules\/@tanstack\//,
            },
          ],
        },
      },
    },
  },
}))
