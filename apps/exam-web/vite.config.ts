import { defineAppConfig } from '@mts241alikhlash/vite-config'

export default defineAppConfig({
  root: import.meta.dirname,
  app: 'exam',
  extra: {
    build: {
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
  },
})
