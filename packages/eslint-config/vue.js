import pluginVue from 'eslint-plugin-vue'
import globals from 'globals'
import tseslint from 'typescript-eslint'
import {
  COMMON_RULES,
  STRICT_TS_RULES,
  STRICT_VUE_RULES,
  TEST_FILES,
  TEST_RULES,
  TYPECHECK_RULES,
  TYPESCRIPT,
  UI_RULES,
  frame,
} from './shared.js'

export const SINGLE_WORD_COMPONENTS = [
  'App',
  'Alert',
  'Avatar',
  'Badge',
  'Breadcrumb',
  'Button',
  'Calendar',
  'Card',
  'Checkbox',
  'Collapsible',
  'Command',
  'Dialog',
  'Field',
  'Input',
  'Label',
  'Pagination',
  'Popover',
  'Progress',
  'Select',
  'Separator',
  'Sheet',
  'Sidebar',
  'Skeleton',
  'Sonner',
  'Stepper',
  'Switch',
  'Table',
  'Tabs',
  'Textarea',
  'Tooltip',
]

export function vue({
  tsconfigRootDir,
  strictUnknown = true,
  ignores = [],
  overrides = [],
}) {
  return frame({
    ignores: ['**/public/', ...ignores],
    overrides,
    body: [
      ...TYPESCRIPT,
      ...pluginVue.configs['flat/recommended'],
      {
        files: ['**/*.{ts,vue}'],
        languageOptions: {
          ecmaVersion: 'latest',
          sourceType: 'module',
          globals: { ...globals.browser, ...globals.es2021 },
          parserOptions: {
            parser: tseslint.parser,
            tsconfigRootDir,
            projectService: true,
            extraFileExtensions: ['.vue'],
          },
        },
        rules: {
          'vue/block-lang': ['error', { script: { lang: 'ts' } }],
          'vue/component-api-style': ['error', ['script-setup']],
          'vue/define-emits-declaration': ['error', 'type-based'],
          'vue/define-props-declaration': ['error', 'type-based'],
          'vue/multi-word-component-names': [
            'error',
            { ignores: SINGLE_WORD_COMPONENTS },
          ],
          'vue/require-default-prop': 'off',
          'vue/no-v-html': 'error',
          'vue/no-undef-components': [
            'error',
            { ignorePatterns: ['RouterView', 'RouterLink'] },
          ],
          ...COMMON_RULES,
          '@typescript-eslint/consistent-type-imports': [
            'error',
            { prefer: 'type-imports' },
          ],
          'no-console': ['error', { allow: ['warn', 'error'] }],
          ...TYPECHECK_RULES,
        },
      },
      ...(strictUnknown
        ? [
            {
              files: ['src/**/*.ts'],
              ignores: TEST_FILES,
              rules: STRICT_TS_RULES,
            },
            {
              files: ['src/**/*.vue'],
              ignores: TEST_FILES,
              rules: STRICT_VUE_RULES,
            },
          ]
        : [
            {
              files: ['**/*.vue'],
              ignores: TEST_FILES,
              rules: UI_RULES,
            },
          ]),
      {
        files: TEST_FILES,
        rules: {
          ...TEST_RULES,
          'vue/one-component-per-file': 'off',
        },
      },
    ],
  })
}
