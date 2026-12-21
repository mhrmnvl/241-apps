import path from 'node:path'
import vuePlugin from '@vitejs/plugin-vue'
import { configDefaults, defineConfig } from 'vitest/config'

export function vue({ root, alias = true } = {}) {
  return defineConfig({
    plugins: [vuePlugin()],
    resolve:
      alias && root
        ? {
            alias: [{ find: '@', replacement: path.resolve(root, './src') }],
          }
        : undefined,
    test: {
      environment: 'node',
      globals: true,
      maxWorkers: 2,
      testTimeout: 20_000,
      exclude: [...configDefaults.exclude, 'smoke/**'],
    },
  })
}
