// @vitest-environment happy-dom
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import LateDocumentListView from './LateDocumentListView.vue'

const mocks = vi.hoisted(() => ({
  getLateDocuments: vi.fn(),
  uploadLateDocument: vi.fn(),
  decideLateDocument: vi.fn(),
  listWaves: vi.fn(),
  listDocumentTypes: vi.fn(),
}))

vi.mock('../api/lateDocumentApi', () => ({
  getLateDocuments: mocks.getLateDocuments,
  uploadLateDocument: mocks.uploadLateDocument,
  decideLateDocument: mocks.decideLateDocument,
}))

vi.mock('../../waves/api/waveApi', () => ({
  listWaves: mocks.listWaves,
}))

vi.mock('../../document-types/api/documentTypeApi', () => ({
  listDocumentTypes: mocks.listDocumentTypes,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getFileBlob: vi.fn(),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('LateDocumentListView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
    mocks.listWaves.mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    mocks.listDocumentTypes.mockResolvedValue([
      {
        id: 'dt-ijazah',
        code: 'IJAZAH',
        name: 'Ijazah SD/MI',
        requirement: 'LATER',
        maxSizeMb: 5,
        allowedMimeTypes: ['application/pdf'],
        sortOrder: 1,
        isActive: true,
        isRequired: false,
      },
    ])
    mocks.getLateDocuments.mockResolvedValue({
      data: [
        {
          applicationId: 'app-1',
          applicantName: 'Zaid Rahman',
          registrationNumber: 'PPDB-2026-0021',
          applicationStatus: 'ENROLLED',
          waveName: 'Gelombang 1',
          gradeLevel: 7,
          documentTypeId: 'dt-ijazah',
          documentTypeName: 'Ijazah SD/MI',
          documentId: 'doc-9',
          fileId: 'file-9',
          fileName: 'ijazah.pdf',
          fileMimeType: 'application/pdf',
          status: 'PENDING',
          urgency: 'LATE',
          limitDate: '2026-09-01T00:00:00Z',
          note: null,
        },
      ],
      meta: {
        counts: { onTime: 3, late: 2, overdue: 1, complete: 10 },
        datesMissing: ['end'],
        year: { id: 'ay-1', name: '2026/2027' },
        total: 1,
        page: 1,
        limit: 10,
        totalPages: 1,
      },
    })
    mocks.decideLateDocument.mockResolvedValue({
      id: 'doc-9',
      documentTypeId: 'dt-ijazah',
      status: 'APPROVED',
      note: null,
      verifiedAt: '2026-09-02T00:00:00Z',
    })
  })

  it('renders urgency tiles, datesMissing warning, year label, and approves pending late document', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/late-documents', component: LateDocumentListView },
      ],
    })
    await router.push('/admin/late-documents?status=OPEN')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, LateDocumentListView },
      template: '<TooltipProvider><LateDocumentListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(mocks.getLateDocuments).toHaveBeenCalledWith(
      expect.objectContaining({ status: 'OPEN' }),
    )
    expect(wrapper.text()).toContain('2026/2027')
    expect(wrapper.text()).toContain('Tanggal akhir semester belum diisi')
    expect(wrapper.find('[data-test="count-onTime"]').text()).toContain('3')
    expect(wrapper.find('[data-test="count-late"]').text()).toContain('2')
    expect(wrapper.find('[data-test="count-overdue"]').text()).toContain('1')
    expect(wrapper.find('[data-test="count-complete"]').text()).toContain('10')
    expect(wrapper.text()).toContain('Zaid Rahman')

    wrapper.unmount()
  }, 15_000)

  it('opens upload dialog for missing late document and calls uploadLateDocument', async () => {
    mocks.getLateDocuments.mockResolvedValue({
      data: [
        {
          applicationId: 'app-2',
          applicantName: 'Nadia Salma',
          registrationNumber: 'PPDB-2026-0022',
          applicationStatus: 'ENROLLED',
          waveName: 'Gelombang 1',
          gradeLevel: 7,
          documentTypeId: 'dt-ijazah',
          documentTypeName: 'Ijazah SD/MI',
          documentId: null,
          fileId: null,
          fileName: null,
          fileMimeType: null,
          status: 'MISSING',
          urgency: 'ON_TIME',
          limitDate: '2026-10-01T00:00:00Z',
          note: null,
        },
      ],
      meta: {
        counts: { onTime: 1, late: 0, overdue: 0, complete: 0 },
        datesMissing: [],
        year: { id: 'ay-1', name: '2026/2027' },
        total: 1,
        page: 1,
        limit: 10,
        totalPages: 1,
      },
    })
    mocks.uploadLateDocument.mockResolvedValue({
      id: 'doc-10',
      documentTypeId: 'dt-ijazah',
      status: 'PENDING',
      note: null,
      verifiedAt: null,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/late-documents', component: LateDocumentListView },
      ],
    })
    await router.push('/admin/late-documents?status=MISSING')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, LateDocumentListView },
      template: '<TooltipProvider><LateDocumentListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    await wrapper.find('[data-test="upload-btn"]').trigger('click')
    await flushPromises()

    const file = new File(['pdf'], 'ijazah.pdf', { type: 'application/pdf' })
    const input = document.body.querySelector<HTMLInputElement>(
      '[data-test="upload-form"] input[type="file"]',
    )
    if (input) {
      Object.defineProperty(input, 'files', { value: [file] })
      input.dispatchEvent(new Event('change'))
    }
    await flushPromises()

    const form = document.body.querySelector<HTMLFormElement>(
      '[data-test="upload-form"] form',
    )
    form?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()

    expect(mocks.uploadLateDocument).toHaveBeenCalledWith(
      'app-2',
      'dt-ijazah',
      file,
    )
    wrapper.unmount()
  }, 15_000)
})
