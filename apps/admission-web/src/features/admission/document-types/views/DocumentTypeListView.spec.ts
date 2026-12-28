// @vitest-environment happy-dom
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { documentTypeSchema } from '../schemas/documentTypeSchema'
import DocumentTypeListView from './DocumentTypeListView.vue'

const mocks = vi.hoisted(() => ({
  listDocumentTypes: vi.fn(),
  createDocumentType: vi.fn(),
  updateDocumentType: vi.fn(),
  deleteDocumentType: vi.fn(),
  reorderDocumentTypes: vi.fn(),
}))

vi.mock('../api/documentTypeApi', () => ({
  listDocumentTypes: mocks.listDocumentTypes,
  createDocumentType: mocks.createDocumentType,
  updateDocumentType: mocks.updateDocumentType,
  deleteDocumentType: mocks.deleteDocumentType,
  reorderDocumentTypes: mocks.reorderDocumentTypes,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('DocumentTypeListView and documentTypeSchema', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
  })

  it('requires lateDueMonths between 1 and 12 only when requirement is LATER', () => {
    expect(
      documentTypeSchema.safeParse({
        name: 'Ijazah',
        requirement: 'LATER',
        lateDueMonths: '',
        isActive: true,
      }).success,
    ).toBe(false)

    const validLater = documentTypeSchema.safeParse({
      name: 'Ijazah',
      requirement: 'LATER',
      lateDueMonths: 3,
      isActive: true,
    })
    expect(validLater.success).toBe(true)

    const validRequired = documentTypeSchema.safeParse({
      name: 'KK',
      requirement: 'REQUIRED',
      lateDueMonths: 3,
      isActive: true,
    })
    expect(validRequired.success).toBe(true)
    if (validRequired.success) {
      expect(validRequired.data.lateDueMonths).toBeNull()
    }
  })

  it('renders document types with requirement labels and lateDueMonths', async () => {
    mocks.listDocumentTypes.mockResolvedValue([
      {
        id: 'dt-1',
        code: 'IJAZAH',
        name: 'Ijazah SD',
        isRequired: false,
        requirement: 'LATER',
        lateDueMonths: 3,
        isActive: true,
        sortOrder: 1,
        documentCount: 0,
      },
    ])

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const Host = defineComponent({
      components: { TooltipProvider, DocumentTypeListView },
      template: '<TooltipProvider><DocumentTypeListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Ijazah SD')
    expect(wrapper.text()).toContain('Susulan · 3 bln')

    const dialog = { closeAlert: vi.fn(), setLoading: vi.fn() }
    wrapper.getComponent(ActionCell).vm.$emit('delete', dialog)
    await flushPromises()
    expect(mocks.deleteDocumentType.mock.calls[0]?.[0]).toBe('dt-1')
    expect(dialog.closeAlert).toHaveBeenCalledOnce()
  }, 15_000)
})
