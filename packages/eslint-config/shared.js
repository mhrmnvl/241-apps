import comments from '@eslint-community/eslint-plugin-eslint-comments/configs'
import js from '@eslint/js'
import prettier from 'eslint-config-prettier/flat'
import tseslint from 'typescript-eslint'

export const GENERATED = [
  '**/dist/',
  '**/node_modules/',
  '**/coverage/',
  '**/src/generated/',
  'eslint.config.mjs',
]

export const TEST_FILES = ['**/*.spec.ts', '**/*.test.ts', '**/__tests__/**']

export const BOUNDARY_PATTERNS = [
  {
    group: ['**/services/*/src/**', '**/*-service/src/**'],
    message: 'Never import a backend service; call it over HTTP.',
  },
  {
    group: ['@mts241alikhlash/*/src/**', '@mts241alikhlash/*/dist/**'],
    message: 'Import a workspace package through its exports, not its files.',
  },
]

const REPLACED_LIBRARIES = [
  { name: 'axios', message: 'Use the generated client of the service.' },
  { name: 'vee-validate', message: 'Use useForm from the ui package.' },
  { name: 'vue-i18n', message: 'Write the Indonesian text in the component.' },
  { name: 'date-fns', message: 'Use web-shared/utils/format.' },
  {
    name: '@tanstack/vue-table',
    message: 'Use DataTable from the ui package.',
  },
]

export function restrictedImports({ except = [] } = {}) {
  return [
    'error',
    {
      patterns: BOUNDARY_PATTERNS,
      paths: REPLACED_LIBRARIES.filter(({ name }) => !except.includes(name)),
    },
  ]
}

export const UNUSED_VARS = [
  'error',
  {
    argsIgnorePattern: '^_',
    varsIgnorePattern: '^_',
    caughtErrorsIgnorePattern: '^_',
  },
]

export const TYPESCRIPT = [
  ...tseslint.configs.recommendedTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
]

export const TYPECHECK_RULES = {
  '@typescript-eslint/prefer-nullish-coalescing': [
    'error',
    { ignorePrimitives: { string: true } },
  ],
  '@typescript-eslint/no-floating-promises': 'error',
  '@typescript-eslint/no-misused-promises': 'error',
  '@typescript-eslint/await-thenable': 'error',
  '@typescript-eslint/no-unsafe-argument': 'error',
  '@typescript-eslint/no-unsafe-assignment': 'error',
  '@typescript-eslint/no-unsafe-call': 'error',
  '@typescript-eslint/no-unsafe-member-access': 'error',
  '@typescript-eslint/no-unsafe-return': 'error',
  '@typescript-eslint/unbound-method': 'error',
  '@typescript-eslint/no-unnecessary-type-assertion': 'error',
  '@typescript-eslint/no-redundant-type-constituents': 'error',
}

export const COMMON_RULES = {
  '@typescript-eslint/no-explicit-any': 'error',
  '@typescript-eslint/no-unused-vars': UNUSED_VARS,
  '@typescript-eslint/no-empty-object-type': 'error',
  '@typescript-eslint/no-namespace': ['error', { allowDeclarations: true }],
  'no-restricted-imports': restrictedImports(),
  '@eslint-community/eslint-comments/require-description': 'error',
  '@eslint-community/eslint-comments/no-unlimited-disable': 'error',
  '@eslint-community/eslint-comments/no-restricted-disable': [
    'error',
    '*',
    '!vue/no-v-html',
  ],
  '@typescript-eslint/ban-ts-comment': [
    'error',
    { 'ts-expect-error': true, 'ts-ignore': true, 'ts-nocheck': true },
  ],
}

const PARSER_NAME = '/^(parse|is|has|assert|read|normalize|to|extract)[A-Z]/'

export const UNKNOWN_PARAM_SELECTOR = {
  selector: `:function:not([returnType.typeAnnotation.type='TSTypePredicate']):not(FunctionDeclaration[id.name=${PARSER_NAME}]):not(VariableDeclarator[id.name=${PARSER_NAME}] > ArrowFunctionExpression) > Identifier[name!=/^(err|error|cause|reason)$/][typeAnnotation.typeAnnotation.type='TSUnknownKeyword']`,
  message:
    'Type this parameter explicitly; unknown is allowed only for catch/onError, type guards, and parsers/extractors.',
}

export const SLICE_PAGE_SELECTOR = {
  selector:
    "CallExpression[callee.property.name='slice'][arguments.length=2][arguments.1.type='BinaryExpression'][arguments.1.operator='+'][arguments.1.left.name=/^(start|offset|from|begin)$/]:has(> BinaryExpression > :matches(Identifier[name=/^(pageSize|limit)$/], MemberExpression > Identifier.property[name=/^(pageSize|limit)$/]))",
  message:
    'Do not slice a table page in the page component: hand every row to DataTable, or let the server page and sort.',
}

export const UNSAFE_CAST_SELECTORS = [
  {
    selector: "TSAsExpression[typeAnnotation.type='TSUnknownKeyword']",
    message:
      'Avoid casting to unknown (`as unknown as ...`); fix the source type.',
  },
  {
    selector: "TSAsExpression[typeAnnotation.type='TSNeverKeyword']",
    message: 'Avoid casting to never (`as never`); align the contract type.',
  },
  {
    selector:
      "TSTypeReference[typeName.name='Promise'] > TSTypeParameterInstantiation > TSUnknownKeyword",
    message:
      'Use Promise<void> or an explicit return type instead of Promise<unknown>.',
  },
]

export const ACTIVE_ITEM_SELECTOR = {
  selector:
    "CallExpression[callee.property.name='find'] > ArrowFunctionExpression > MemberExpression.body[property.name='isActive']",
  message:
    'Use findActive from web-shared/utils/academic-period; it never falls back to an old item.',
}

export const QUERY_KEY_SELECTOR = {
  selector:
    "Property[key.name='queryKey'] > ArrayExpression > Literal:first-child",
  message: 'Take the key from queryKeys.ts; a key has one place.',
}

const ROLE_NAMES =
  'SUPER_ADMIN|OPERATOR|TEACHER|HOMEROOM_TEACHER|LIBRARIAN|TREASURER|FINANCE_STAFF|HEAD_OF_ADMINISTRATION|CURRICULUM_STAFF|STUDENT_AFFAIRS_STAFF|VICE_PRINCIPAL_[A-Z_]+|[A-Z]+_ADMIN'
const ROLE_MESSAGE =
  'Ask for a permission with can(...) from useRoleGuard; a role never decides what a person sees.'

export const ROLE_SELECTORS = [
  {
    selector: `Literal[value=/^(${ROLE_NAMES})$/]`,
    message: ROLE_MESSAGE,
  },
  {
    selector:
      "CallExpression[callee.property.name=/^(includes|some)$/] > MemberExpression.callee > .object:matches(Identifier[name='roles'], MemberExpression[property.name='roles'], MemberExpression[object.name='roles'], MemberExpression[object.property.name='roles'])",
    message: ROLE_MESSAGE,
  },
]

const APP_SELECTORS = [
  UNKNOWN_PARAM_SELECTOR,
  ACTIVE_ITEM_SELECTOR,
  QUERY_KEY_SELECTOR,
  ...ROLE_SELECTORS,
]

export const STRICT_TS_RULES = {
  'no-restricted-syntax': ['error', ...APP_SELECTORS, ...UNSAFE_CAST_SELECTORS],
}

export const STRICT_VUE_RULES = {
  'no-restricted-syntax': [
    'error',
    ...APP_SELECTORS,
    SLICE_PAGE_SELECTOR,
    ...UNSAFE_CAST_SELECTORS,
  ],
}

export function frame({ ignores = [], body, overrides = [] }) {
  return [
    { ignores: [...GENERATED, ...ignores] },
    {
      linterOptions: {
        reportUnusedDisableDirectives: 'error',
        reportUnusedInlineConfigs: 'error',
      },
    },
    js.configs.recommended,
    comments.recommended,
    ...body,
    ...overrides,
    prettier,
  ]
}

export const MAX_FILE_LINES = 220

export const SOURCE_RULES = {
  'max-lines': ['error', { max: MAX_FILE_LINES, skipBlankLines: true }],
  'no-alert': 'error',
}

export const TEST_RULES = {
  '@typescript-eslint/ban-ts-comment': [
    'error',
    {
      'ts-expect-error': 'allow-with-description',
      'ts-ignore': true,
      'ts-nocheck': true,
    },
  ],
  'no-restricted-syntax': 'off',
  '@typescript-eslint/unbound-method': 'off',
  '@typescript-eslint/no-explicit-any': 'off',
  '@typescript-eslint/no-unsafe-argument': 'off',
  '@typescript-eslint/no-unsafe-assignment': 'off',
  '@typescript-eslint/no-unsafe-call': 'off',
  '@typescript-eslint/no-unsafe-member-access': 'off',
  '@typescript-eslint/no-unsafe-return': 'off',
}
