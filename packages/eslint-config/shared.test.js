import { expect, test } from 'bun:test'
import { Linter } from 'eslint'
import {
  MAX_FILE_LINES,
  ROLE_SELECTORS,
  SOURCE_RULES,
  restrictedImports,
} from './shared.js'

const linter = new Linter()

function problems(code) {
  return linter
    .verify(code, {
      languageOptions: { ecmaVersion: 'latest', sourceType: 'module' },
      rules: {
        ...SOURCE_RULES,
        'no-restricted-syntax': ['error', ...ROLE_SELECTORS],
        'no-restricted-imports': restrictedImports(),
      },
    })
    .map((problem) => problem.ruleId)
}

test.each([
  "const allowed = role === 'SUPER_ADMIN'",
  "const allowed = role === 'ACADEMIC_ADMIN'",
  'const allowed = roles.includes(name)',
  'const allowed = user.roles.includes(name)',
  'const allowed = roles.value.includes(name)',
  'const allowed = user.value.roles.some((role) => role === name)',
  'const allowed = store.user?.roles.includes(name)',
])('refuses a decision by role: %s', (code) => {
  expect(problems(code)).toContain('no-restricted-syntax')
})

test('allows a decision by permission', () => {
  expect(
    problems("const allowed = can('students.read') && ids.includes(id)"),
  ).toEqual([])
})

test('refuses a replaced library, except where it is wrapped', () => {
  expect(problems("import axios from 'axios'")).toEqual([
    'no-restricted-imports',
  ])
  const [, { paths }] = restrictedImports({ except: ['@tanstack/vue-table'] })
  expect(paths.map(({ name }) => name)).not.toContain('@tanstack/vue-table')
  expect(paths.map(({ name }) => name)).toContain('axios')
})

test('counts the filled lines of a file', () => {
  const file = (lines) => 'call()\n\n'.repeat(lines)
  expect(problems(file(MAX_FILE_LINES))).toEqual([])
  expect(problems(file(MAX_FILE_LINES + 1))).toEqual(['max-lines'])
})
