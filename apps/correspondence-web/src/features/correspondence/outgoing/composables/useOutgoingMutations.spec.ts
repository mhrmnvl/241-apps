// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { outgoingService } from '../services/outgoingService'
import type { OutgoingLetter } from '../types'
import { useOutgoingMutations } from './useOutgoingMutations'

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

vi.mock('../services/outgoingService', () => ({
  outgoingService: {
    create: vi.fn(),
    uploadArchiveFile: vi.fn(),
    reserve: vi.fn(),
    issue: vi.fn(),
    voidLetter: vi.fn(),
    duplicate: vi.fn(),
    remove: vi.fn(),
  },
}))

const createdLetter: OutgoingLetter = {
  id: 'letter-ext-1',
  categoryId: 'cat-1',
  templateId: null,
  mode: 'EXTERNAL_UPLOAD',
  status: 'ISSUED',
  layoutType: 'FORMAL_LETTER',
  letterYear: 2026,
  sequenceNumber: 1,
  letterNumber: '001/PPI-MTs/SUnd/XII/2026',
  letterDate: '2026-12-07',
  hijriDateText: null,
  city: 'Bandung',
  subject: 'Arsip Eksternal',
  recipientSummary: null,
  attachmentLabel: '-',
  showRecipientBlock: false,
  recipientHtml: null,
  showBasmalah: false,
  showHijriDate: true,
  showClosingMotto: false,
  bodyHtml: null,
  decreeSections: null,
  hasAppendix: false,
  appendixTitle: null,
  appendixHtml: null,
  signerId: null,
  useDigitalSignature: false,
  useDigitalStamp: false,
  subjectEntityType: null,
  subjectEntityId: null,
  letterheadSnapshot: null,
  signerSnapshot: null,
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

function mountMutations() {
  let api: ReturnType<typeof useOutgoingMutations> | null = null
  const Host = defineComponent({
    setup() {
      api = useOutgoingMutations()
      return () => null
    },
  })
  const wrapper = mount(Host, {
    global: {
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
  return { wrapper, api: api! }
}

describe('useOutgoingMutations', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(outgoingService.create).mockResolvedValue(createdLetter)
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('maps ServiceRequestError code on partial external archive upload failure via extractCorrespondenceError', async () => {
    vi.mocked(outgoingService.uploadArchiveFile).mockRejectedValueOnce(
      new ServiceRequestError(400, {
        statusCode: 400,
        code: 'FILE_TOO_LARGE',
        message: 'Payload too large',
      }),
    )

    const { wrapper, api } = mountMutations()
    const file = new File(['abc'], 'scan.pdf', { type: 'application/pdf' })
    const result = await api.createExternalMutation.mutateAsync({
      payload: {
        categoryId: 'cat-1',
        mode: 'EXTERNAL_UPLOAD',
        subject: 'Arsip Eksternal',
      },
      archiveFile: file,
    })
    await flushPromises()

    expect(result.letter.id).toBe('letter-ext-1')
    expect(result.uploadError).toBeInstanceOf(ServiceRequestError)
    expect(toast.error).toHaveBeenCalledWith(
      'Ukuran berkas melebihi batas maksimal 5 MB.',
    )
    expect(toast.error).not.toHaveBeenCalledWith('Payload too large')
    wrapper.unmount()
  })

  it('formats 500 ServiceRequestError in Indonesian instead of leaking raw English message', async () => {
    vi.mocked(outgoingService.uploadArchiveFile).mockRejectedValueOnce(
      new ServiceRequestError(500, {
        statusCode: 500,
        message: 'Internal Server Error',
      }),
    )

    const { wrapper, api } = mountMutations()
    const file = new File(['abc'], 'scan.pdf', { type: 'application/pdf' })
    await api.createExternalMutation.mutateAsync({
      payload: {
        categoryId: 'cat-1',
        mode: 'EXTERNAL_UPLOAD',
        subject: 'Arsip Eksternal',
      },
      archiveFile: file,
    })
    await flushPromises()

    expect(toast.error).toHaveBeenCalledTimes(1)
    const msg = vi.mocked(toast.error).mock.calls[0]?.[0]
    expect(typeof msg).toBe('string')
    if (typeof msg === 'string') {
      expect(msg).not.toBe('Internal Server Error')
      expect(msg).toMatch(/gangguan|coba lagi|gagal/i)
    }
    wrapper.unmount()
  })

  it('uses Indonesian partial-failure recovery fallback for unexpected Error on archive upload', async () => {
    vi.mocked(outgoingService.uploadArchiveFile).mockRejectedValueOnce(
      new Error('Unexpected upload failure'),
    )

    const { wrapper, api } = mountMutations()
    const file = new File(['abc'], 'scan.pdf', { type: 'application/pdf' })
    await api.createExternalMutation.mutateAsync({
      payload: {
        categoryId: 'cat-1',
        mode: 'EXTERNAL_UPLOAD',
        subject: 'Arsip Eksternal',
      },
      archiveFile: file,
    })
    await flushPromises()

    expect(toast.error).toHaveBeenCalledWith(
      'Surat terdaftar, tetapi unggah berkas arsip gagal. Silakan unggah ulang dari aksi baris.',
    )
    expect(toast.error).not.toHaveBeenCalledWith('Unexpected upload failure')
    wrapper.unmount()
  })
})
