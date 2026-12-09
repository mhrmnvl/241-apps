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
import { lettersApi } from '../api/lettersApi'
import LinkIncidentEvidenceDialog from '../components/LinkIncidentEvidenceDialog.vue'
import LetterFormView from '../views/LetterFormView.vue'

type LetterDetailDto = components['schemas']['LetterDetailDto']

const EXISTING_DRAFT: LetterDetailDto = {
  id: 'ltr-draft-1',
  letterType: 'WARNING_LETTER',
  warningLevel: 2,
  status: 'DRAFT',
  semesterId: 'sem-1',
  academicYearLabel: '2026/2027',
  letterYear: 2026,
  sequenceNumber: null,
  letterNumber: null,
  letterDate: '2026-12-08',
  city: 'Garut',
  subject: 'Surat Peringatan II',
  attachmentLabel: '-',
  subjectKind: 'STUDENT',
  studentId: 'stu-1',
  studentUserId: 'usr-s1',
  studentNis: '241001',
  studentName: 'Ahmad Fauzi',
  classroomName: 'VIII-A',
  birthPlaceDate: 'Garut, 10 Mei 2012',
  parentName: 'Bapak Hasan',
  recipientName: 'Bapak Hasan',
  recipientAddress: 'Kp. Sukamaju',
  details: {
    type: 'WARNING_LETTER',
    warningLevel: 2,
    ethicsArticle: 'Pasal 14 Ayat 2',
    ethicsDescription: 'Meninggalkan asrama tanpa izin',
    escalationNote: 'Catatan eskalasi yang harus tetap utuh',
  },
  bodyText: 'Isi paragraf surat peringatan.',
  incidentId: 'inc-keep-99',
  caseId: 'case-keep-77',
  activityId: null,
  linkedIncident: {
    id: 'inc-keep-99',
    kind: 'VIOLATION',
    occurredOn: '2026-12-01',
    summary: 'Keluar asrama',
  },
  linkedCase: {
    id: 'case-keep-77',
    caseNumber: 'BK-2026-0001',
    title: 'Kasus Kedisiplinan',
    status: 'IN_PROGRESS',
  },
  linkedActivity: null,
  primarySignerId: 'sig-keep-1',
  secondarySignerId: null,
  includeStudentSignature: false,
  includeParentSignature: true,
  useDigitalSignature: true,
  useDigitalStamp: false,
  letterhead: {
    academicYearCode: '26.27',
    accreditationBar: null,
    addressLines: 'Jl. Raya Al-Ikhlash',
    arabicInstitutionName: 'معهد الإخلاص',
    closingMottoArabic: 'والسلام عليكم',
    defaultCity: 'Garut',
    email: null,
    institutionCode: 'MTs-241',
    institutionTitle: 'MTS PERSIS 241 AL-IKHLASH',
    logoAttachmentId: null,
    numberPattern: '{seq}/{inst}/{code}/{romanMonth}/{year}',
    phone: null,
    stampAttachmentId: null,
  },
  signers: [],
  subjects: [],
  attachments: [],
  signedArchive: null,
  issuedAt: null,
  issuedByUserId: null,
  issuedByName: null,
  voidedAt: null,
  voidedByUserId: null,
  voidedByName: null,
  voidReason: null,
  notes: 'Catatan internal rahasia draf',
  createdByUserId: 'usr-bk',
  createdByName: 'Guru BK',
  updatedByUserId: null,
  createdAt: '2026-12-08T07:00:00Z',
  updatedAt: '2026-12-08T07:00:00Z',
}

describe('LetterFormView edit preservation & LinkIncidentEvidenceDialog permission gating', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('fetches GET /counseling-letters/{id} on edit and preserves omitted/linked fields on PATCH', async () => {
    setActivePinia(createPinia())
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'usr-1',
      identifier: 'bk1',
      isActive: true,
      name: 'Guru BK',
      roles: [],
      permissions: [
        'counseling-letters.read',
        'counseling-letters.update',
        'counseling-dashboard.read',
      ],
    })

    const getSpy = vi
      .spyOn(counselingClient, 'GET')
      .mockImplementation((path) => {
        if (path === '/counseling-letters/{id}') {
          return Promise.resolve({
            data: { statusCode: 200, message: 'Success', data: EXISTING_DRAFT },
            response: new Response(null, { status: 200 }),
          })
        }
        if (
          path === '/counseling-references/student-context' ||
          path === '/counseling-references/students/{studentId}/context'
        ) {
          return Promise.resolve({
            data: {
              statusCode: 200,
              message: 'Success',
              data: {
                studentId: 'stu-1',
                studentUserId: 'usr-s1',
                nis: '241001',
                fullName: 'Ahmad Fauzi',
                classroomId: 'cls-8a',
                classroomName: 'VIII-A',
                fatherName: 'Bapak Hasan',
                motherName: null,
                guardianName: null,
              },
            },
            response: new Response(null, { status: 200 }),
          })
        }
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: [] },
          response: new Response(null, { status: 200 }),
        })
      })

    const patchSpy = vi.spyOn(counselingClient, 'PATCH').mockResolvedValue({
      data: { statusCode: 200, message: 'Success', data: EXISTING_DRAFT },
      response: new Response(null, { status: 200 }),
    })

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/letters', component: { template: '<div />' } },
        { path: '/letters/:id', component: { template: '<div />' } },
        { path: '/letters/:id/edit', component: LetterFormView },
      ],
    })
    await router.push('/letters/ltr-draft-1/edit')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const Host = defineComponent({
      setup() {
        return () => h(TooltipProvider, null, () => h(LetterFormView))
      },
    })

    const wrapper = mount(Host, {
      attachTo: document.body,
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient }]],
      },
    })
    await flushPromises()

    expect(
      getSpy.mock.calls.some((call) => call[0] === '/counseling-letters/{id}'),
    ).toBe(true)

    const subjectInput = wrapper.find('input[name="subject"]')
    await subjectInput.setValue('Surat Peringatan II Revisi')

    await wrapper.find('form').trigger('submit')
    await flushPromises()

    expect(patchSpy).toHaveBeenCalledTimes(1)
    const patchBody = Reflect.get(patchSpy.mock.calls[0]?.[1] ?? {}, 'body')
    expect(patchBody).toEqual(
      expect.objectContaining({
        subject: 'Surat Peringatan II Revisi',
        incidentId: 'inc-keep-99',
        caseId: 'case-keep-77',
        notes: 'Catatan internal rahasia draf',
        primarySignerId: 'sig-keep-1',
        parentName: 'Bapak Hasan',
      }),
    )

    wrapper.unmount()
  })

  it('gates LinkIncidentEvidenceDialog incident queries on counseling-incidents.read and disables confirm on error', async () => {
    setActivePinia(createPinia())
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'usr-1',
      identifier: 'bk1',
      isActive: true,
      name: 'Guru BK',
      roles: [],
      permissions: ['counseling-letters.update'],
    })

    const getSpy = vi
      .spyOn(counselingClient, 'GET')
      .mockRejectedValue(new Error('Incident fetch failed'))

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const Host = defineComponent({
      setup() {
        return () =>
          h(TooltipProvider, null, () =>
            h(LinkIncidentEvidenceDialog, {
              open: true,
              letter: EXISTING_DRAFT,
            }),
          )
      },
    })

    const wrapper = mount(Host, {
      attachTo: document.body,
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
      },
    })
    await flushPromises()

    expect(
      getSpy.mock.calls.some((call) => call[0] === '/counseling-incidents'),
    ).toBe(false)
    expect(document.body.textContent).toContain('Akses insiden diperlukan')
    const confirmNoPerm = document.body.querySelector<HTMLButtonElement>(
      '[data-testid="confirm-link-evidence"]',
    )
    expect(confirmNoPerm?.disabled).toBe(true)
    wrapper.unmount()
    document.body.innerHTML = ''

    authStore.setUser({
      id: 'usr-1',
      identifier: 'bk1',
      isActive: true,
      name: 'Guru BK',
      roles: [],
      permissions: ['counseling-letters.update', 'counseling-incidents.read'],
    })
    const queryClientWithPerm = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapperWithError = mount(
      defineComponent({
        setup() {
          return () =>
            h(TooltipProvider, null, () =>
              h(LinkIncidentEvidenceDialog, {
                open: true,
                letter: EXISTING_DRAFT,
              }),
            )
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [[VueQueryPlugin, { queryClient: queryClientWithPerm }]],
        },
      },
    )
    await flushPromises()

    expect(
      getSpy.mock.calls.some((call) => call[0] === '/counseling-incidents'),
    ).toBe(true)
    expect(document.body.textContent).toContain(
      'Gagal memuat data bukti insiden',
    )
    const confirmOnErr = document.body.querySelector<HTMLButtonElement>(
      '[data-testid="confirm-link-evidence"]',
    )
    expect(confirmOnErr?.disabled).toBe(true)
    wrapperWithError.unmount()
  })

  it('serializes multipart FormData cleanly for uploadAttachment and uploadSignedArchive', async () => {
    const postSpy = vi.spyOn(counselingClient, 'POST').mockResolvedValue({
      data: { statusCode: 200, message: 'Success', data: EXISTING_DRAFT },
      response: new Response(null, { status: 200 }),
    })

    const file = new File(['pdf'], 'arsip.pdf', { type: 'application/pdf' })
    await lettersApi.uploadSignedArchive('ltr-draft-1', file)
    await lettersApi.uploadAttachment('ltr-draft-1', {
      file,
      label: 'Lampiran Dokumen',
      includeInPrint: true,
      sortOrder: 2,
    })

    expect(postSpy).toHaveBeenCalledTimes(2)
    const archiveSerializer = Reflect.get(
      postSpy.mock.calls[0]?.[1] ?? {},
      'bodySerializer',
    )
    const archiveForm =
      typeof archiveSerializer === 'function'
        ? (archiveSerializer as () => unknown)()
        : null
    expect(archiveForm).toBeInstanceOf(FormData)
    if (archiveForm instanceof FormData) {
      expect(archiveForm.get('file')).toBe(file)
    }

    const attachmentSerializer = Reflect.get(
      postSpy.mock.calls[1]?.[1] ?? {},
      'bodySerializer',
    )
    const attachmentForm =
      typeof attachmentSerializer === 'function'
        ? (attachmentSerializer as () => unknown)()
        : null
    expect(attachmentForm).toBeInstanceOf(FormData)
    if (attachmentForm instanceof FormData) {
      expect(attachmentForm.get('file')).toBe(file)
      expect(attachmentForm.get('label')).toBe('Lampiran Dokumen')
      expect(attachmentForm.get('includeInPrint')).toBe('true')
      expect(attachmentForm.get('sortOrder')).toBe('2')
    }
  })
})
