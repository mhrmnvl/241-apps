// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { rowActionProps } from '@mts241alikhlash/ui/test/data-table-cards'
import PackageReviewListView from './PackageReviewListView.vue'
import type { ExamPackageSummary } from '../types'

const { push, filters, loadReferences } = vi.hoisted(() => ({
  push: vi.fn(),
  filters: { value: null as null | Record<string, { value: string }> },
  loadReferences: vi.fn(),
}))

const sampleRow: ExamPackageSummary = {
  id: 'p1',
  title: 'ASAS Matematika',
  subjectId: 'math',
  gradeId: 'g7',
  status: 'SUBMITTED',
  lockedAt: null,
  createdById: 'u1',
  createdAt: '2026-10-29T00:00:00.000Z',
  updatedAt: '2026-10-29T03:30:00.000Z',
  itemCount: 12,
}

vi.mock('vue-router', () => ({ useRouter: () => ({ push }) }))
vi.mock('@mts241alikhlash/web-shared/composables/useBreadcrumbs', () => ({
  useBreadcrumbs: vi.fn(),
}))
vi.mock('../services/examPackageService', () => ({
  examPackageService: { loadReferences },
}))
vi.mock('../composables/usePackageList', () => ({
  usePackageList: (captured: Record<string, { value: string }>) => {
    filters.value = captured
    return {
      packages: ref([sampleRow]),
      totalItems: ref(1),
      loading: ref(false),
      listError: ref(null),
      filtersPending: ref(false),
      refresh: vi.fn(),
    }
  },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const button = defineComponent({
  props: { variant: String, disabled: Boolean },
  template: '<button :disabled="disabled" type="button"><slot /></button>',
})
const searchInput = defineComponent({
  props: { modelValue: String, label: String },
  template: '<input />',
})

describe('PackageReviewListView', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
  })

  it('asks for the submitted packages only', async () => {
    const wrapper = mount(PackageReviewListView, {
      global: {
        stubs: {
          Card: passthrough,
          Alert: passthrough,
          AlertDescription: passthrough,
          Button: button,
          SearchInput: searchInput,
          PackageFilterFields: passthrough,
          PackageHistoryDialog: passthrough,
          ActionCell: passthrough,
        },
      },
    })
    await flushPromises()

    expect(filters.value?.status.value).toBe('SUBMITTED')
    expect(filters.value?.subjectId.value).toBe('ALL')
    expect(loadReferences).toHaveBeenCalled()
    wrapper.unmount()
  })

  it('opens the review page from the row action', async () => {
    const wrapper = mount(PackageReviewListView, {
      global: {
        stubs: {
          Card: passthrough,
          Alert: passthrough,
          AlertDescription: passthrough,
          Button: button,
          SearchInput: searchInput,
          PackageFilterFields: passthrough,
          PackageHistoryDialog: passthrough,
          ActionCell: passthrough,
        },
      },
    })
    await flushPromises()

    rowActionProps(wrapper, sampleRow).onView?.()

    expect(push).toHaveBeenCalledWith('/exam/package-approvals/p1')
    wrapper.unmount()
  })
})
