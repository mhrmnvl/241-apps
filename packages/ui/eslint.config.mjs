import { restrictedImports, vue } from '@mts241alikhlash/eslint-config'

export default vue({
  tsconfigRootDir: import.meta.dirname,
  overrides: [
    {
      files: ['src/**/*.{ts,vue}'],
      rules: {
        'no-restricted-imports': restrictedImports({
          except: ['@tanstack/vue-table'],
        }),
      },
    },
  ],
})
