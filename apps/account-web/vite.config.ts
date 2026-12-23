import { defineAppConfig } from '@mts241alikhlash/vite-config'

export default defineAppConfig({
  root: import.meta.dirname,
  app: 'account',
  extra: { server: { port: Number(process.env.PORT ?? 5180) } },
})
