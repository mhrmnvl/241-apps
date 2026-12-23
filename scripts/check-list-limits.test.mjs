import { describe, expect, test } from 'bun:test'
import { listLimitProblems } from './check-list-limits.mjs'

const FILE = 'apps/exam-web/src/view.ts'

describe('listLimitProblems', () => {
  test.each([
    ['a large limit', 'api.list({ page: 1, limit: 100 })'],
    ['a limit just above 20', 'api.list({ limit: 21 })'],
    ['a grouped number', 'api.list({ limit: 1_000 })'],
    ['a page size ref', 'const pageSize = ref(10)'],
    ['a prefixed page size ref', 'const loanPageSize = ref(10)'],
    ['a typed limit ref', 'const limit = ref<number>(50)'],
    ['a reset to a number', 'limit.value = 10'],
    [
      'a page size in the URL',
      "const s = useQueryState('limit', queryInt(10))",
    ],
    [
      'a page size default',
      "useQueryState<number>('limit', { defaultValue: 10 })",
    ],
    ['a numeric page size', '<DataTable :page-size="25" />'],
    ['a conditional pager', '<T :hide-pagination="rows.length <= 50" />'],
    [
      'a conditional pager over lines',
      '<T\n  :hide-pagination="\n    rows.length < 25\n  "\n/>',
    ],
  ])('rejects %s', (_, source) => {
    expect(listLimitProblems(FILE, source)).toHaveLength(1)
  })

  test.each([
    [
      'the shared constant',
      'const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)',
    ],
    ['an existence probe', 'api.list({ page: 1, limit: 1 })'],
    ['a short suggestion list', 'api.search({ q, limit: 20 })'],
    ['the fixed cards of the public site', '{ page, limit: 12 }'],
    ['a pager that is always hidden', '<DataTable hide-pagination />'],
    ['a passed limit', 'fetchAllPages((page, limit) => list({ page, limit }))'],
  ])('accepts %s', (_, source) => {
    expect(listLimitProblems(FILE, source)).toEqual([])
  })

  test('accepts the finance pickers until their endpoints page', () => {
    const file =
      'apps/finance-web/src/features/finance/bills/composables/useBillsReferences.ts'
    const picker = 'referencesService.searchStudents({ limit: 1000 })'
    expect(listLimitProblems(file, picker)).toEqual([])
    expect(listLimitProblems(FILE, picker)).toHaveLength(1)
    expect(listLimitProblems(file, 'list({ limit: 1000 })')).toHaveLength(1)
  })
})
