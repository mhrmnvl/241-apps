// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import DocumentReviewView from './DocumentReviewView.vue'

const mocks = vi.hoisted(() => ({
  getDocumentReviewDetail: vi.fn(),
  saveDocumentDecision: vi.fn(),
  sendDocumentReview: vi.fn(),
  getFileBlob: vi.fn(),
}))

vi.mock('../api/documentReviewApi', () => ({
  getDocumentReviewDetail: mocks.getDocumentReviewDetail,
  saveDocumentDecision: mocks.saveDocumentDecision,
  sendDocumentReview: mocks.sendDocumentReview,
}))

vi.mock('../../shared/api/referenceApi', () => ({
  getFileBlob: mocks.getFileBlob,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

const OPTIONAL_SLOT = {
  documentTypeId: 'dt-2',
  code: 'KIP',
  name: 'KIP',
  isRequired: false,
  document: null,
}

describe('DocumentReviewView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
    mocks.getFileBlob.mockResolvedValue(
      new Blob(['img'], { type: 'image/png' }),
    )
    mocks.saveDocumentDecision.mockResolvedValue({
      id: 'doc-1',
      documentTypeId: 'dt-1',
      status: 'APPROVED',
      note: null,
      verifiedAt: '2026-05-11T00:00:00Z',
      file: {
        id: 'file-1',
        mimeType: 'image/png',
        originalName: 'kk.png',
        storageKey: 'kk.png',
      },
    })
    mocks.sendDocumentReview.mockResolvedValue({
      outcome: 'APPROVED',
      status: 'VERIFIED',
      verified: true,
    })
  })

  it('saves silent document approve decision and sends final review outcome', async () => {
    mocks.getDocumentReviewDetail
      .mockResolvedValueOnce({
        applicationId: 'app-1',
        applicantName: 'Aisyah Putri',
        registrationNumber: 'PPDB-2026-0010',
        waveName: 'Gelombang 1',
        status: 'SUBMITTED',
        submittedAt: '2026-05-10T08:00:00Z',
        revisionNote: null,
        paymentStatus: 'VERIFIED',
        readOnly: false,
        slots: [
          {
            documentTypeId: 'dt-1',
            code: 'KK',
            name: 'Kartu Keluarga',
            isRequired: true,
            document: {
              id: 'doc-1',
              documentTypeId: 'dt-1',
              status: 'PENDING',
              note: null,
              verifiedAt: null,
              file: {
                id: 'file-1',
                mimeType: 'image/png',
                originalName: 'kk.png',
                storageKey: 'kk.png',
              },
            },
          },
          OPTIONAL_SLOT,
        ],
      })
      .mockResolvedValue({
        applicationId: 'app-1',
        applicantName: 'Aisyah Putri',
        registrationNumber: 'PPDB-2026-0010',
        waveName: 'Gelombang 1',
        status: 'SUBMITTED',
        submittedAt: '2026-05-10T08:00:00Z',
        revisionNote: null,
        paymentStatus: 'VERIFIED',
        readOnly: false,
        slots: [
          {
            documentTypeId: 'dt-1',
            code: 'KK',
            name: 'Kartu Keluarga',
            isRequired: true,
            document: {
              id: 'doc-1',
              documentTypeId: 'dt-1',
              status: 'APPROVED',
              note: null,
              verifiedAt: '2026-05-11T00:00:00Z',
              file: {
                id: 'file-1',
                mimeType: 'image/png',
                originalName: 'kk.png',
                storageKey: 'kk.png',
              },
            },
          },
          OPTIONAL_SLOT,
        ],
      })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/admin/document-reviews',
          component: { template: '<div />' },
        },
        {
          path: '/admin/document-reviews/:applicationId',
          component: DocumentReviewView,
        },
        { path: '/admin/applicants/:id', component: { template: '<div />' } },
      ],
    })
    await router.push('/admin/document-reviews/app-1')
    await router.isReady()

    const wrapper = mount(DocumentReviewView, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Aisyah Putri')
    expect(wrapper.text()).toContain('Kartu Keluarga')

    const approveBtn = wrapper.find('[data-test="approve"]')
    await approveBtn.trigger('click')
    await flushPromises()

    expect(mocks.saveDocumentDecision).toHaveBeenCalledWith('app-1', 'doc-1', {
      status: 'APPROVED',
      note: null,
    })

    const sendBtn = wrapper.find('[data-test="open-send"]')
    await sendBtn.trigger('click')
    await flushPromises()

    const confirmBtn = document.body.querySelector<HTMLButtonElement>(
      '[data-test="confirm-send"]',
    )
    confirmBtn?.click()
    await flushPromises()

    expect(mocks.sendDocumentReview).toHaveBeenCalledWith('app-1', {
      dataNote: null,
    })
    wrapper.unmount()
  }, 15_000)

  it('sends revision request with dataNote via data-note dialog', async () => {
    mocks.getDocumentReviewDetail.mockResolvedValue({
      applicationId: 'app-2',
      applicantName: 'Hasan Ali',
      registrationNumber: 'PPDB-2026-0012',
      waveName: 'Gelombang 1',
      status: 'SUBMITTED',
      submittedAt: '2026-05-10T08:00:00Z',
      revisionNote: null,
      paymentStatus: 'VERIFIED',
      readOnly: false,
      slots: [],
    })
    mocks.sendDocumentReview.mockResolvedValue({
      outcome: 'REVISION_REQUESTED',
      status: 'REVISION_NEEDED',
      verified: false,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/admin/document-reviews',
          component: { template: '<div />' },
        },
        {
          path: '/admin/document-reviews/:applicationId',
          component: DocumentReviewView,
        },
      ],
    })
    await router.push('/admin/document-reviews/app-2')
    await router.isReady()

    const wrapper = mount(DocumentReviewView, {
      attachTo: document.body,
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    await wrapper.find('[data-test="open-data-note"]').trigger('click')
    await flushPromises()

    const textarea = document.body.querySelector<HTMLTextAreaElement>(
      '[data-test="note-form"] textarea',
    )
    expect(textarea).not.toBeNull()
    if (textarea) {
      textarea.value = 'Lengkapi kode pos pada alamat rumah'
      textarea.dispatchEvent(new Event('input', { bubbles: true }))
    }
    await flushPromises()
    const submitBtn = document.body.querySelector<HTMLButtonElement>(
      '[data-test="note-form"] button[type="submit"]',
    )
    submitBtn?.click()
    await flushPromises()

    expect(mocks.sendDocumentReview).toHaveBeenCalledWith('app-2', {
      dataNote: 'Lengkapi kode pos pada alamat rumah',
    })
    wrapper.unmount()
  }, 15_000)
})
