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
import LetterDetailView from '../views/LetterDetailView.vue'

type LetterDetailDto = components['schemas']['LetterDetailDto']

function createLetterDetail(
  overrides: Partial<LetterDetailDto> = {},
): LetterDetailDto {
  return {
    id: 'ltr-1',
    letterType: 'PARENT_SUMMONS',
    warningLevel: null,
    status: 'DRAFT',
    semesterId: 'sem-1',
    academicYearLabel: '2026/2027',
    letterYear: 2026,
    sequenceNumber: null,
    letterNumber: null,
    letterDate: '2026-12-08',
    city: 'Garut',
    subject: 'Panggilan Orang Tua/Wali Santri',
    attachmentLabel: '-',
    subjectKind: 'STUDENT',
    studentId: 'stu-1',
    studentUserId: 'usr-s1',
    studentNis: '241001',
    studentName: 'Ahmad Fauzi',
    classroomName: 'VIII-A',
    birthPlaceDate: null,
    parentName: 'Bapak Hasan',
    recipientName: 'Orang Tua/Wali Ahmad Fauzi',
    recipientAddress: 'Garut',
    details: {
      type: 'PARENT_SUMMONS',
      meetingDate: '2026-12-10',
      meetingDay: 'Kamis',
      meetingTime: '09:00 WIB',
      meetingPlace: 'Ruang BK',
      purpose: 'Pembinaan santri',
    },
    bodyText: 'Dengan hormat, mengharap kehadiran Bapak/Ibu.',
    incidentId: null,
    caseId: null,
    activityId: null,
    linkedIncident: null,
    linkedCase: null,
    linkedActivity: null,
    primarySignerId: 'sig-1',
    secondarySignerId: null,
    includeStudentSignature: false,
    includeParentSignature: false,
    useDigitalSignature: false,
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
    notes: null,
    createdByUserId: 'usr-bk',
    createdByName: 'Guru BK',
    updatedByUserId: null,
    createdAt: '2026-12-08T07:00:00Z',
    updatedAt: '2026-12-08T07:00:00Z',
    ...overrides,
  }
}

async function mountLetterDetail(
  letter: LetterDetailDto,
  permissions: string[],
) {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'usr-1',
    identifier: 'bk1',
    isActive: true,
    name: 'Guru BK',
    roles: [],
    permissions,
  })

  vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
    if (path === '/counseling-letters/{id}') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: letter },
        response: new Response(null, { status: 200 }),
      })
    }
    return Promise.resolve({
      data: {
        statusCode: 200,
        message: 'Success',
        data: [],
        meta: { total: 0, page: 1, limit: 100 },
      },
      response: new Response(null, { status: 200 }),
    })
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/letters', component: { template: '<div />' } },
      { path: '/letters/:id', component: LetterDetailView },
      { path: '/letters/:id/edit', component: { template: '<div />' } },
      { path: '/letters/:id/print', component: { template: '<div />' } },
    ],
  })
  await router.push('/letters/ltr-1')
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(LetterDetailView))
    },
  })

  const wrapper = mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })
  await flushPromises()
  return { wrapper, router }
}

const ALL_LETTER_PERMS = [
  'counseling-letters.read',
  'counseling-letters.update',
  'counseling-letters.issue',
  'counseling-letters.void',
  'counseling-letters.delete',
]

describe('LetterDetailView lifecycle & permission gating', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('shows Edit, Issue, Delete, and Print for DRAFT letters with full permissions', async () => {
    const { wrapper } = await mountLetterDetail(
      createLetterDetail({ status: 'DRAFT' }),
      ALL_LETTER_PERMS,
    )

    expect(wrapper.find('[data-testid="edit-letter-button"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="issue-letter-button"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="delete-letter-button"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="print-letter-button"]').exists()).toBe(
      true,
    )
    expect(
      wrapper.find('[data-testid="upload-signed-archive-button"]').exists(),
    ).toBe(false)
    expect(wrapper.find('[data-testid="void-letter-button"]').exists()).toBe(
      false,
    )
    wrapper.unmount()
  })

  it('hides Edit and Delete and shows Print, Upload Signed Scan, and Void for ISSUED letters', async () => {
    const { wrapper } = await mountLetterDetail(
      createLetterDetail({
        status: 'ISSUED',
        letterNumber: '001/MTs-241/PO/XII/2026',
      }),
      ALL_LETTER_PERMS,
    )

    expect(wrapper.find('[data-testid="edit-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="delete-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="issue-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="print-letter-button"]').exists()).toBe(
      true,
    )
    expect(
      wrapper.find('[data-testid="upload-signed-archive-button"]').exists(),
    ).toBe(true)
    expect(wrapper.find('[data-testid="void-letter-button"]').exists()).toBe(
      true,
    )
    wrapper.unmount()
  })

  it('shows Print, Download Scan, Replace Scan, and Void while hiding Edit and Delete for SIGNED_ARCHIVED letters', async () => {
    const { wrapper } = await mountLetterDetail(
      createLetterDetail({
        status: 'SIGNED_ARCHIVED',
        letterNumber: '001/MTs-241/PO/XII/2026',
        signedArchive: {
          id: 'att-archive',
          originalName: 'scan-surat.pdf',
          mimeType: 'application/pdf',
          sizeBytes: 51200,
          ownerModule: 'LETTER_ARCHIVE',
          createdAt: '2026-12-08T09:00:00Z',
        },
      }),
      ALL_LETTER_PERMS,
    )

    expect(wrapper.find('[data-testid="edit-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="delete-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="print-letter-button"]').exists()).toBe(
      true,
    )
    expect(
      wrapper.find('[data-testid="download-signed-archive-button"]').exists(),
    ).toBe(true)
    expect(
      wrapper.find('[data-testid="upload-signed-archive-button"]').text(),
    ).toContain('Ganti Scan')
    expect(wrapper.find('[data-testid="void-letter-button"]').exists()).toBe(
      true,
    )
    wrapper.unmount()
  })

  it('displays voidReason banner and hides write lifecycle actions for VOID letters', async () => {
    const { wrapper } = await mountLetterDetail(
      createLetterDetail({
        status: 'VOID',
        letterNumber: '001/MTs-241/PO/XII/2026',
        voidReason: 'Jadwal pertemuan dijadwalkan ulang',
        voidedByName: 'Waka Kesantrian',
      }),
      ALL_LETTER_PERMS,
    )

    expect(wrapper.text()).toContain('Jadwal pertemuan dijadwalkan ulang')
    expect(wrapper.find('[data-testid="edit-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="issue-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="delete-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="void-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="print-letter-button"]').exists()).toBe(
      true,
    )
    wrapper.unmount()
  })

  it('hides all write actions for read-only users and keeps Print visible', async () => {
    const { wrapper } = await mountLetterDetail(
      createLetterDetail({ status: 'DRAFT' }),
      ['counseling-letters.read'],
    )

    expect(wrapper.find('[data-testid="print-letter-button"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="edit-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="issue-letter-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="delete-letter-button"]').exists()).toBe(
      false,
    )
    expect(
      wrapper.find('[data-testid="upload-signed-archive-button"]').exists(),
    ).toBe(false)
    expect(wrapper.find('[data-testid="void-letter-button"]').exists()).toBe(
      false,
    )
    wrapper.unmount()
  })
})
