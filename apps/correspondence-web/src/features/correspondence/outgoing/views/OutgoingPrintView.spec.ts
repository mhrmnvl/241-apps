// @vitest-environment jsdom
import { defineComponent } from 'vue'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { settingsService } from '@/features/correspondence/settings/services/settingsService'
import type { CorrespondenceSetting } from '@/features/correspondence/settings/types'
import { outgoingService } from '../services/outgoingService'
import type { OutgoingLetter } from '../types'
import OutgoingPrintView from './OutgoingPrintView.vue'

const routeState = vi.hoisted((): { params: Record<string, string> } => ({
  params: { id: 'letter-issued-1' },
}))
const mockRouterPush = vi.hoisted(() => vi.fn())

vi.mock('vue-router', () => ({
  useRoute: () => ({
    params: routeState.params,
    meta: { breadcrumbs: [] },
  }),
  useRouter: () => ({
    push: mockRouterPush,
  }),
}))

vi.mock('../services/outgoingService', () => ({
  outgoingService: {
    getById: vi.fn(),
    downloadArchiveFile: vi.fn(),
    downloadSnapshotAssetOrNull: vi.fn(),
  },
}))

vi.mock('@/features/correspondence/settings/services/settingsService', () => ({
  settingsService: {
    getSetting: vi.fn(),
    listSigners: vi.fn(),
  },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })

const sampleSetting: CorrespondenceSetting = {
  id: '00000000-0000-4000-8000-000000000001',
  key: 'default',
  institutionCode: 'PPI-MTs',
  defaultCity: 'Bandung',
  arabicInstitutionName: 'المدرسة',
  institutionTitle: 'MADRASAH TSANAWIYAH PERSIS 241 AL-IKHLASH',
  addressLines: 'Bandung, Jawa Barat',
  phone: null,
  email: null,
  accreditationBar: null,
  logoStorageKey: 'live-logo.png',
  stampStorageKey: 'live-stamp.png',
  basmalahStorageKey: null,
  closingMottoArabic: 'المسلمين',
  defaultNumberPattern: '{seq}/{inst}/{code}/{romanMonth}/{year}',
  updatedById: null,
  createdAt: '2026-01-01T00:00:00.000Z',
  updatedAt: '2026-01-01T00:00:00.000Z',
}

const issuedLetter: OutgoingLetter = {
  id: 'letter-issued-1',
  categoryId: 'cat-1',
  templateId: null,
  mode: 'COMPOSED',
  status: 'ISSUED',
  layoutType: 'FORMAL_LETTER',
  letterYear: 2026,
  sequenceNumber: 1,
  letterNumber: '001/PPI-MTs/SPem/XII/2026',
  letterDate: '2026-12-07',
  hijriDateText: '27 Jumadil Akhir 1448 H',
  city: 'Bandung',
  subject: 'Pemberitahuan Libur',
  recipientSummary: 'Wali Siswa',
  attachmentLabel: '-',
  showRecipientBlock: true,
  recipientHtml: '<p>Kepada Yth.<br>Wali Siswa</p>',
  showBasmalah: true,
  showHijriDate: true,
  showClosingMotto: true,
  bodyHtml: '<p>Dengan hormat, kami beritahukan libur semester.</p>',
  decreeSections: null,
  hasAppendix: false,
  appendixTitle: null,
  appendixHtml: null,
  signerId: 'signer-1',
  useDigitalSignature: true,
  useDigitalStamp: true,
  subjectEntityType: null,
  subjectEntityId: null,
  letterheadSnapshot: {
    institutionCode: 'PPI-MTs',
    defaultCity: 'Bandung',
    arabicInstitutionName: 'المدرسة',
    institutionTitle: 'MADRASAH TSANAWIYAH PERSIS 241 AL-IKHLASH',
    addressLines: 'Bandung, Jawa Barat',
    phone: null,
    email: null,
    accreditationBar: null,
    logoStorageKey: 'snap-logo.png',
    stampStorageKey: 'snap-stamp.png',
    basmalahStorageKey: null,
    closingMottoArabic: 'المسلمين',
  },
  signerSnapshot: {
    name: 'H. Ahmad Fauzi',
    title: 'Kepala Madrasah',
    nip: '19780101',
    signatureStorageKey: 'snap-sig.png',
  },
  archiveFileStorageKey: null,
  archiveFileOriginalName: null,
  archiveFileMimeType: null,
  archiveFileSizeBytes: null,
  issuedAt: '2026-12-07T00:00:00.000Z',
  issuedById: 'user-1',
  voidedAt: null,
  voidedById: null,
  voidReason: null,
  notes: null,
  createdById: 'user-1',
  updatedById: 'user-1',
  createdAt: '2026-12-07T00:00:00.000Z',
  updatedAt: '2026-12-07T00:00:00.000Z',
}

function mountPrintView() {
  return mount(OutgoingPrintView, {
    global: {
      stubs: {
        Tooltip: passthrough,
        TooltipTrigger: passthrough,
        TooltipContent: passthrough,
        TooltipProvider: passthrough,
      },
      plugins: [
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
    },
  })
}

describe('OutgoingPrintView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    routeState.params = { id: 'letter-issued-1' }
    vi.mocked(outgoingService.getById).mockResolvedValue(issuedLetter)
    vi.mocked(outgoingService.downloadSnapshotAssetOrNull).mockResolvedValue(
      null,
    )
    vi.mocked(settingsService.getSetting).mockResolvedValue(sampleSetting)
    vi.mocked(settingsService.listSigners).mockResolvedValue([])
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('renders .no-print print toolbar with background graphics hint and calls window.print()', async () => {
    const printSpy = vi
      .spyOn(window, 'print')
      .mockImplementation(() => undefined)
    const wrapper = mountPrintView()
    await flushPromises()

    expect(wrapper.find('.no-print').exists()).toBe(true)
    expect(wrapper.text()).toMatch(/Grafis latar belakang|Background graphics/i)
    expect(wrapper.text()).toContain('001/PPI-MTs/SPem/XII/2026')
    expect(wrapper.text()).toContain(
      'Dengan hormat, kami beritahukan libur semester.',
    )

    expect(outgoingService.downloadSnapshotAssetOrNull).toHaveBeenCalledWith(
      'letter-issued-1',
      'logo',
      true,
    )
    expect(outgoingService.downloadSnapshotAssetOrNull).toHaveBeenCalledWith(
      'letter-issued-1',
      'stamp',
      true,
    )
    expect(outgoingService.downloadSnapshotAssetOrNull).toHaveBeenCalledWith(
      'letter-issued-1',
      'signature',
      true,
    )

    await wrapper.get('[data-testid="print-trigger-button"]').trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)
    wrapper.unmount()
  })

  it('blocks print document for EXTERNAL_UPLOAD letters and offers archive download', async () => {
    routeState.params = { id: 'letter-ext-1' }
    vi.mocked(outgoingService.getById).mockResolvedValueOnce({
      ...issuedLetter,
      id: 'letter-ext-1',
      mode: 'EXTERNAL_UPLOAD',
      archiveFileStorageKey: 'archive/ext.pdf',
      archiveFileOriginalName: 'surat-eksternal.pdf',
    })

    const wrapper = mountPrintView()
    await flushPromises()

    expect(wrapper.find('[data-testid="print-trigger-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="letter-print-document"]').exists()).toBe(
      false,
    )
    expect(wrapper.text()).toContain('Surat Arsip Eksternal')
    expect(wrapper.text()).toContain('Unduh Berkas Arsip')
    wrapper.unmount()
  })

  it('renders DRAFT letters from live settings and signers using snapshot-asset endpoints', async () => {
    routeState.params = { id: 'letter-draft-1' }
    vi.mocked(outgoingService.getById).mockResolvedValueOnce({
      ...issuedLetter,
      id: 'letter-draft-1',
      status: 'DRAFT',
      letterNumber: null,
      letterheadSnapshot: null,
      signerSnapshot: null,
      signerId: 'live-signer-1',
      useDigitalSignature: true,
      useDigitalStamp: false,
      issuedAt: null,
      issuedById: null,
    })
    vi.mocked(settingsService.listSigners).mockResolvedValueOnce([
      {
        id: 'live-signer-1',
        employeeId: null,
        userId: null,
        name: 'Ustadz Live Signer',
        title: 'Plt. Kepala Madrasah',
        nip: '19850101',
        signatureStorageKey: 'live-sig.png',
        isDefault: true,
        isActive: true,
        createdAt: '2026-01-01T00:00:00.000Z',
        updatedAt: '2026-01-01T00:00:00.000Z',
      },
    ])

    const wrapper = mountPrintView()
    await flushPromises()

    expect(wrapper.text()).toContain('Ustadz Live Signer')
    expect(wrapper.text()).toContain('Plt. Kepala Madrasah')
    expect(outgoingService.downloadSnapshotAssetOrNull).toHaveBeenCalledWith(
      'letter-draft-1',
      'logo',
      true,
    )
    expect(outgoingService.downloadSnapshotAssetOrNull).toHaveBeenCalledWith(
      'letter-draft-1',
      'signature',
      true,
    )
    expect(
      outgoingService.downloadSnapshotAssetOrNull,
    ).not.toHaveBeenCalledWith('letter-draft-1', 'stamp', true)
    wrapper.unmount()
  })

  it('shows reserved-only alert with edit action instead of blank print document for RESERVED_ONLY letters', async () => {
    routeState.params = { id: 'letter-reserved-1' }
    vi.mocked(outgoingService.getById).mockResolvedValueOnce({
      ...issuedLetter,
      id: 'letter-reserved-1',
      mode: 'RESERVED_ONLY',
      status: 'RESERVED',
      subject: '',
      bodyHtml: '<p></p>',
      letterheadSnapshot: null,
      signerSnapshot: null,
      issuedAt: null,
      issuedById: null,
    })

    const wrapper = mountPrintView()
    await flushPromises()

    expect(wrapper.find('[data-testid="print-trigger-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="letter-print-document"]').exists()).toBe(
      false,
    )
    expect(wrapper.text()).toMatch(/reservasi/i)

    await wrapper
      .get('[data-testid="open-reserved-editor-button"]')
      .trigger('click')
    expect(mockRouterPush).toHaveBeenCalledWith('/outgoing/letter-reserved-1')
    wrapper.unmount()
  })

  it('warns before printing when the logo, stamp or signature fails to load', async () => {
    vi.mocked(outgoingService.downloadSnapshotAssetOrNull).mockImplementation(
      (_id, slot) =>
        slot === 'signature'
          ? Promise.reject(new Error('offline'))
          : Promise.resolve(null),
    )
    const wrapper = mountPrintView()
    await flushPromises()

    const warning = wrapper.get('[data-testid="letter-parts-failed"]')
    expect(warning.classes()).toContain('no-print')
    expect(warning.text()).toContain('sebelum mencetak')

    vi.mocked(outgoingService.downloadSnapshotAssetOrNull).mockResolvedValue(
      null,
    )
    await warning.get('button').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="letter-parts-failed"]').exists()).toBe(
      false,
    )
  })

  it('warns before printing a draft when the letterhead settings fail to load', async () => {
    vi.mocked(outgoingService.getById).mockResolvedValue({
      ...issuedLetter,
      status: 'DRAFT',
    })
    vi.mocked(settingsService.getSetting).mockRejectedValue(
      new Error('offline'),
    )
    const wrapper = mountPrintView()
    await flushPromises()

    expect(wrapper.get('[data-testid="letter-parts-failed"]').text()).toContain(
      'sebelum mencetak',
    )
  })
})
