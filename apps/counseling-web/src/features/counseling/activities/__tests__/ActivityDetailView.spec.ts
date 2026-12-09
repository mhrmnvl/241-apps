// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import { activitiesApi } from '../api/activitiesApi'
import ActivityDetailView from '../views/ActivityDetailView.vue'

type ActivityDetailDto = components['schemas']['ActivityDetailDto']

const SAMPLE_ACTIVITY_DETAIL: ActivityDetailDto = {
  id: 'act-99',
  title: 'Mabit Kelas VIII',
  category: 'MABIT',
  semesterId: 'sem-1',
  academicYearLabel: '2026/2027',
  startDate: '2026-12-18',
  endDate: '2026-12-19',
  location: 'Masjid & Aula Madrasah',
  picUserId: 'emp-u1',
  picNameSnapshot: 'Ustadz Hasan',
  participantCount: 120,
  status: 'ONGOING',
  summary: 'Malam bina iman dan taqwa semester ganjil.',
  documentCount: 1,
  linkedLetterCount: 1,
  documents: [
    {
      id: 'doc-1',
      activityId: 'act-99',
      docType: 'PROPOSAL',
      title: 'Proposal Mabit 2026',
      notes: 'Sudah disetujui kepala madrasah',
      sortOrder: 1,
      createdAt: '2026-12-01T08:00:00Z',
      attachment: {
        id: 'att-doc-1',
        originalName: 'proposal-mabit.pdf',
        mimeType: 'application/pdf',
        sizeBytes: 204800,
        ownerModule: 'ACTIVITY',
        createdAt: '2026-12-01T08:00:00Z',
      },
    },
  ],
  linkedLetters: [
    {
      id: 'let-1',
      letterDate: '2026-12-10',
      letterNumber: '015/MTs.241/XII/2026',
      letterType: 'DISPENSATION',
      status: 'ISSUED',
      subject: 'Dispensasi Panitia Mabit',
    },
  ],
  createdByUserId: 'usr-1',
  updatedByUserId: null,
  createdAt: '2026-12-01T08:00:00Z',
  updatedAt: '2026-12-01T08:00:00Z',
}

function mockDetailGet() {
  return vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
    if (path === '/counseling-references/semesters') {
      return Promise.resolve({
        data: {
          statusCode: 200,
          message: 'Success',
          data: [
            {
              id: 'sem-1',
              name: 'Ganjil 2026/2027',
              academicYearId: 'ay-1',
              academicYearName: '2026/2027',
              isActive: true,
              startDate: '2026-07-01',
              endDate: '2026-12-31',
              typeName: 'ODD',
            },
          ],
        },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-references/employees') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-attachments/{id}/content') {
      return Promise.resolve({
        data: new Blob(['pdf-content'], { type: 'application/pdf' }),
        response: new Response(null, { status: 200 }),
      })
    }
    return Promise.resolve({
      data: {
        statusCode: 200,
        message: 'Success',
        data: SAMPLE_ACTIVITY_DETAIL,
      },
      response: new Response(null, { status: 200 }),
    })
  })
}

async function mountActivityDetail(permissions: string[]) {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    identifier: 'bk1',
    isActive: true,
    name: 'Staf Kesantrian',
    roles: [],
    permissions,
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/activities', component: { template: '<div />' } },
      { path: '/activities/:id', component: ActivityDetailView },
      { path: '/letters/:id', component: { template: '<div />' } },
      { path: '/letters/create', component: { template: '<div />' } },
    ],
  })
  await router.push('/activities/act-99')
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(ActivityDetailView))
    },
  })

  const wrapper = mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, router }
}

describe('ActivityDetailView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('gates upload, delete, and dispensation letter creation by permission while showing documents, download, and linked letters', async () => {
    const getSpy = mockDetailGet()
    const createObjectUrlSpy = vi
      .spyOn(URL, 'createObjectURL')
      .mockReturnValue('blob:mock-url')
    const revokeObjectUrlSpy = vi
      .spyOn(URL, 'revokeObjectURL')
      .mockImplementation(() => undefined)

    const readOnly = await mountActivityDetail(['counseling-activities.read'])
    await flushPromises()

    expect(readOnly.wrapper.text()).toContain('Mabit Kelas VIII')
    expect(readOnly.wrapper.text()).toContain('Proposal Mabit 2026')
    expect(readOnly.wrapper.text()).toContain('Proposal')
    expect(readOnly.wrapper.text()).toContain('Dispensasi Panitia Mabit')
    expect(readOnly.wrapper.text()).toContain('015/MTs.241/XII/2026')
    expect(
      readOnly.wrapper
        .find('[data-testid="upload-activity-document-button"]')
        .exists(),
    ).toBe(false)
    expect(
      readOnly.wrapper
        .find('[data-testid="create-activity-dispensation-letter"]')
        .exists(),
    ).toBe(false)
    expect(
      readOnly.wrapper
        .find('[data-testid="delete-activity-doc-button"]')
        .exists(),
    ).toBe(false)

    const downloadBtn = readOnly.wrapper.find(
      '[data-testid="download-activity-doc-button"]',
    )
    expect(downloadBtn.exists()).toBe(true)
    await downloadBtn.trigger('click')
    await flushPromises()

    expect(getSpy).toHaveBeenCalledWith(
      '/counseling-attachments/{id}/content',
      {
        params: { path: { id: 'att-doc-1' }, query: { download: true } },
        parseAs: 'blob',
      },
    )
    expect(createObjectUrlSpy).toHaveBeenCalledTimes(1)
    expect(revokeObjectUrlSpy).toHaveBeenCalledWith('blob:mock-url')

    const linkedLetterLink = readOnly.wrapper
      .findAll('a')
      .find((a) => a.attributes('href') === '/letters/let-1')
    expect(linkedLetterLink).toBeDefined()

    readOnly.wrapper.unmount()
    document.body.innerHTML = ''

    const manager = await mountActivityDetail([
      'counseling-activities.read',
      'counseling-activities.manage',
      'counseling-letters.create',
    ])
    await flushPromises()

    expect(
      manager.wrapper
        .find('[data-testid="upload-activity-document-button"]')
        .exists(),
    ).toBe(true)
    expect(
      manager.wrapper
        .find('[data-testid="delete-activity-doc-button"]')
        .exists(),
    ).toBe(true)
    const dispBtn = manager.wrapper.find(
      '[data-testid="create-activity-dispensation-letter"]',
    )
    expect(dispBtn.exists()).toBe(true)
    expect(dispBtn.attributes('href')).toContain(
      '/letters/create?activityId=act-99&letterType=DISPENSATION',
    )

    manager.wrapper.unmount()
  })

  it('preserves upload dialog inputs on error and clears them only after mutateAsync succeeds', async () => {
    mockDetailGet()
    const postSpy = vi
      .spyOn(counselingClient, 'POST')
      .mockRejectedValueOnce(new Error('Upload failed'))
      .mockResolvedValueOnce({
        data: {
          statusCode: 201,
          message: 'Created',
          data: {
            id: 'doc-2',
            activityId: 'act-99',
            docType: 'RUNDOWN',
            title: 'Susunan Acara Mabit',
            notes: 'Revisi final',
            sortOrder: 2,
            createdAt: '2026-12-02T01:00:00Z',
            attachment: {
              id: 'att-doc-2',
              originalName: 'rundown.pdf',
              mimeType: 'application/pdf',
              sizeBytes: 1024,
              ownerModule: 'ACTIVITY',
              createdAt: '2026-12-02T01:00:00Z',
            },
          },
        },
        response: new Response(null, { status: 201 }),
      })

    const { wrapper } = await mountActivityDetail([
      'counseling-activities.read',
      'counseling-activities.manage',
    ])
    await flushPromises()

    await wrapper
      .find('[data-testid="upload-activity-document-button"]')
      .trigger('click')
    await flushPromises()

    const dialog = document.body.querySelector('[data-slot="dialog-content"]')
    expect(dialog).not.toBeNull()

    const titleInput = dialog?.querySelector(
      'input[name="title"]',
    ) as HTMLInputElement | null
    const notesInput = dialog?.querySelector(
      'textarea[name="notes"]',
    ) as HTMLTextAreaElement | null
    const fileInput = dialog?.querySelector(
      'input[type="file"]',
    ) as HTMLInputElement | null

    expect(titleInput).not.toBeNull()
    expect(notesInput).not.toBeNull()
    expect(fileInput).not.toBeNull()

    if (titleInput) {
      titleInput.value = 'Susunan Acara Mabit'
      titleInput.dispatchEvent(new Event('input', { bubbles: true }))
    }
    if (notesInput) {
      notesInput.value = 'Revisi final'
      notesInput.dispatchEvent(new Event('input', { bubbles: true }))
    }
    const file = new File(['hello'], 'rundown.pdf', {
      type: 'application/pdf',
    })
    if (fileInput) {
      Object.defineProperty(fileInput, 'files', {
        value: [file],
        configurable: true,
      })
      fileInput.dispatchEvent(new Event('change', { bubbles: true }))
    }
    await flushPromises()

    const submitBtn = Array.from(dialog?.querySelectorAll('button') ?? []).find(
      (btn) => btn.textContent?.includes('Unggah Dokumen'),
    )
    expect(submitBtn).toBeDefined()
    submitBtn?.click()
    await flushPromises()

    expect(postSpy).toHaveBeenCalledTimes(1)
    expect(dialog?.textContent).toContain('rundown.pdf')
    expect(titleInput?.value).toBe('Susunan Acara Mabit')
    expect(notesInput?.value).toBe('Revisi final')

    submitBtn?.click()
    await flushPromises()

    expect(postSpy).toHaveBeenCalledTimes(2)
    expect(
      document.body.querySelector('[data-slot="dialog-content"]'),
    ).toBeNull()

    await wrapper
      .find('[data-testid="upload-activity-document-button"]')
      .trigger('click')
    await flushPromises()
    const reopened = document.body.querySelector('[data-slot="dialog-content"]')
    const reopenedTitle = reopened?.querySelector(
      'input[name="title"]',
    ) as HTMLInputElement | null
    expect(reopenedTitle?.value).toBe('')
    expect(reopened?.textContent).not.toContain('rundown.pdf')

    wrapper.unmount()
  })

  it('serializes multipart FormData via bodySerializer without casts on uploadDocument', async () => {
    const postSpy = vi.spyOn(counselingClient, 'POST').mockResolvedValue({
      data: {
        statusCode: 201,
        message: 'Created',
        data: SAMPLE_ACTIVITY_DETAIL.documents[0],
      },
      response: new Response(null, { status: 201 }),
    })

    const file = new File(['hello'], 'proposal.pdf', {
      type: 'application/pdf',
    })
    await activitiesApi.uploadDocument('act-99', {
      file,
      docType: 'PROPOSAL',
      title: 'Proposal Mabit',
      notes: 'Final',
      sortOrder: 1,
    })

    expect(postSpy).toHaveBeenCalledTimes(1)
    const calls = Reflect.get(postSpy.mock, 'calls')
    const firstCall = Array.isArray(calls) ? calls[0] : undefined
    const path = Array.isArray(firstCall) ? firstCall[0] : undefined
    const init = Array.isArray(firstCall) ? firstCall[1] : undefined
    expect(path).toBe('/counseling-activities/{id}/documents')
    const serializer =
      init && typeof init === 'object'
        ? Reflect.get(init, 'bodySerializer')
        : undefined
    expect(typeof serializer).toBe('function')
    const serialized =
      typeof serializer === 'function'
        ? (serializer as () => unknown)()
        : undefined
    expect(serialized).toBeInstanceOf(FormData)
    if (serialized instanceof FormData) {
      expect(serialized.get('file')).toBe(file)
      expect(serialized.get('docType')).toBe('PROPOSAL')
      expect(serialized.get('title')).toBe('Proposal Mabit')
      expect(serialized.get('notes')).toBe('Final')
      expect(serialized.get('sortOrder')).toBe('1')
    }
  })

  it('loads semesterName for read-only viewers with counseling-dashboard.read while still skipping employees fetch', async () => {
    const getSpy = mockDetailGet()
    const { wrapper } = await mountActivityDetail([
      'counseling-activities.read',
      'counseling-dashboard.read',
    ])
    await flushPromises()

    expect(wrapper.text()).toContain('Ganjil 2026/2027')
    expect(
      getSpy.mock.calls.some(
        (call) => call[0] === '/counseling-references/semesters',
      ),
    ).toBe(true)
    expect(
      getSpy.mock.calls.some(
        (call) => call[0] === '/counseling-references/employees',
      ),
    ).toBe(false)

    wrapper.unmount()
  })
})
