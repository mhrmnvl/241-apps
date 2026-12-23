import path from 'node:path'
import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { defineConfig, mergeConfig } from 'vite'
import { APP_SERVICES, SERVICE_ROUTES } from './service-routes.js'

const NOT_FOUND = false

function serviceUrl(service, port) {
  return (
    process.env[`${service.toUpperCase()}_SERVICE_URL`] ??
    `http://localhost:${port}`
  )
}

function ownedPrefixes(routes) {
  const owners = new Map()
  for (const [service, { prefixes }] of Object.entries(routes)) {
    for (const prefix of prefixes) {
      if (owners.has(prefix)) {
        throw new Error(
          `${prefix} belongs to both ${owners.get(prefix)} and ${service}`,
        )
      }
      owners.set(prefix, service)
    }
  }
  return [...owners].sort(([a], [b]) => b.length - a.length)
}

function openPageOnly(request) {
  return request.headers['sec-fetch-mode'] === 'navigate'
    ? request.url
    : NOT_FOUND
}

export function buildServiceProxy(services, routes = SERVICE_ROUTES) {
  const proxyOptions = (service) => ({
    target: serviceUrl(service, routes[service].port),
    changeOrigin: true,
    secure: false,
  })
  const health = services.map((service) => [
    `^/health/${service}(?:[?]|$)`,
    { ...proxyOptions(service), rewrite: () => '/health' },
  ])
  const prefixes = ownedPrefixes(routes).map(([prefix, service]) => [
    `^${prefix}(?:[/?]|$)`,
    services.includes(service)
      ? proxyOptions(service)
      : { ...proxyOptions(service), bypass: openPageOnly },
  ])
  return Object.fromEntries([...health, ...prefixes])
}

export function defineAppConfig({ root, app, extra = {} }) {
  const { port, services } = APP_SERVICES[app]
  return defineConfig(({ mode }) =>
    mergeConfig(
      {
        optimizeDeps: { exclude: ['@mts241alikhlash/ui'] },
        server: { port, proxy: buildServiceProxy(services) },
        plugins: [vue(), tailwindcss()],
        resolve: {
          tsconfigPaths: true,
          dedupe: ['vue', 'pinia', 'vue-router'],
          alias: [{ find: '@', replacement: path.resolve(root, './src') }],
        },
        build: {
          target: ['chrome107', 'edge107', 'firefox104', 'safari16'],
          outDir: mode === 'development' ? 'dist-dev' : 'dist',
          assetsDir: '_app',
        },
      },
      extra,
    ),
  )
}
