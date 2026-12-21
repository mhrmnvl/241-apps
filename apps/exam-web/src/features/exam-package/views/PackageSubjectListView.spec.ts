// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { useExamBankStore } from '@/features/exam-bank/stores/examBankStore'
import { useExamPackageStore } from '../stores/examPackageStore'
import type { ExamPackageSummary } from '../types'
import PackageSubjectListView from './PackageSubjectListView.vue'

const { push, replace, getPackages, loadBankRefs, loadPkgRefs, permissions } =
  vi.hoisted(() => ({
    push: vi.fn(),
    replace: vi.fn(),
    getPackages: vi.fn(),
    loadBankRefs: vi.fn(),
    loadPkgRefs: vi.fn(),
    permissions: new Set<string>(),
  }))

vi.mock('vue-router', () => ({
  useRouter: () => ({ push, replace }),
}))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => permissions.has(code),
  }),
}))
vi.mock('../api/examPackageApi', () => ({
  examPackageApi: {
    getPackages: (query?: unknown) => getPackages(query),
  },
}))
vi.mock('../services/examPackageService', () => ({
  examPackageService: { loadReferences: loadPkgRefs },
}))
vi.mock('@/features/exam-bank/services/examBankService', () => ({
  examBankService: { loadReferences: loadBankRefs },
}))

const pkg = (
  overrides: Partial<ExamPackageSummary> = {},
): ExamPackageSummary => ({
  id: 'p1',
  title: 'ASAS Matematika',
  subjectId: 'math',
  gradeId: 'g7',
  status: 'DRAFT',
  lockedAt: null,
  createdById: 'u1',
  createdAt: '2026-10-30T00:00:00.000Z',
  updatedAt: '2026-10-30T00:00:00.000Z',
  itemCount: 20,
  ...overrides,
})

const passthrough = defineComponent({ template: '<div><slot /></div>' })

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(PackageSubjectListView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: {
        Tooltip: passthrough,
        TooltipTrigger: passthrough,
        TooltipContent: passthrough,
        PackageCreateDialog: defineComponent({ template: '<div />' }),
      },
    },
  })
}

describe('PackageSubjectListView', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    permissions.clear()
    permissions.add('exam-packages.read')
    permissions.add('exam-packages.create')
    vi.clearAllMocks()
    loadBankRefs.mockResolvedValue(undefined)
    loadPkgRefs.mockResolvedValue(undefined)
  })

  it('groups packages per subject and navigates on row click', async () => {
    const bankStore = useExamBankStore()
    bankStore.scope = { all: true, pairs: [] }
    bankStore.subjects = [
      { id: 'math', name: 'Matematika' },
      { id: 'ipa', name: 'IPA' },
    ]
    useExamPackageStore().subjects = bankStore.subjects
    getPackages.mockResolvedValue({
      data: [
        pkg({ id: 'p1', subjectId: 'math', status: 'DRAFT' }),
        pkg({ id: 'p2', subjectId: 'math', status: 'APPROVED' }),
        pkg({ id: 'p3', subjectId: 'ipa', status: 'SUBMITTED' }),
      ],
      meta: { total: 3, page: 1, limit: 100 },
    })

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Matematika')
    expect(wrapper.text()).toContain('2 paket')
    expect(wrapper.text()).toContain('IPA')
    expect(wrapper.text()).toContain('1 paket')
    expect(wrapper.text()).not.toContain('Menunggu')
    expect(replace).not.toHaveBeenCalled()

    const rows = wrapper.findAll('tbody tr')
    await rows[0].trigger('click')
    expect(push).toHaveBeenCalledWith('/exam/packages/subjects/ipa')
  })

  it('redirects automatically when a scoped teacher only has one subject', async () => {
    const bankStore = useExamBankStore()
    bankStore.scope = {
      all: false,
      pairs: [
        {
          subjectId: 'math',
          subjectName: 'Matematika',
          gradeId: 'g7',
          gradeLevel: 7,
          gradeName: 'VII',
        },
      ],
    }
    getPackages.mockResolvedValue({
      data: [pkg()],
      meta: { total: 1, page: 1, limit: 100 },
    })

    mountView()
    await flushPromises()

    expect(replace).toHaveBeenCalledWith('/exam/packages/subjects/math')
  })
})
