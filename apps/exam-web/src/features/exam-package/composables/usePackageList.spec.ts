import { expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { usePackageList } from './usePackageList'

const names = ['IX-A', 'VIII-A', 'VII-B', 'VII-A']

vi.mock('@/features/exam-bank/composables/usePagedList', () => ({
  usePagedList: () => ({
    items: ref(names.map((name) => ({ gradeId: name, title: name }))),
  }),
}))
vi.mock('../stores/examPackageStore', () => ({
  useExamPackageStore: () => ({
    grades: [],
    gradeName: (id: string) => id,
  }),
}))

it('orders packages by class level, then by title', () => {
  const all = ref('ALL')
  const { packages } = usePackageList(
    { search: ref(''), subjectId: all, gradeId: all, status: all },
    ref(1),
    ref(50),
  )
  expect(packages.value.map(({ title }) => title)).toEqual([
    'VII-A',
    'VII-B',
    'VIII-A',
    'IX-A',
  ])
})
