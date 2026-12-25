// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { incomingService } from '../services/incomingService'
import type { IncomingLetter } from '../types'
import IncomingDetailView from './IncomingDetailView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const mockRouterPush = vi.hoisted(() => vi.fn())
const routeHolder = vi.hoisted(() => ({
  route: null as { params: Record<string, string> } | null,
}))

vi.mock('vue-router', async () => {
  const { reactive } = await import('vue')
  const route = reactive<{
    params: Record<string, string>
    meta: { breadcrumbs: never[] }
  }>({
    params: { id: 'inc-1' },
    meta: { breadcrumbs: [] },
  })
  routeHolder.route = route
  return {
    useRoute: () => route,
    useRouter: () => ({
      push: mockRouterPush,
    }),
    RouterLink: defineComponent({
      props: { to: [String, Object] },
      template: '<a><slot /></a>',
    }),
  }
})

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
    hasAnyPermission: (...codes: string[]) =>
      codes.some((code) => held.codes.includes(code)),
  }),
}))

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

vi.mock('../services/incomingService', () => ({
  incomingService: {
    getById: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
    uploadFile: vi.fn(),
    downloadFile: vi.fn(),
    createDisposition: vi.fn(),
    updateDisposition: vi.fn(),
    removeDisposition: vi.fn(),
    searchEmployees: vi.fn(),
  },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})
const alertDialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})
const selectStub = defineComponent({
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div :data-model-value="modelValue"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const datePickerStub = defineComponent({
  props: { modelValue: String, disabled: Boolean, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :id="id" :value="modelValue" :disabled="disabled" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  AlertDialog: alertDialogStub,
  AlertDialogContent: passthrough,
  AlertDialogHeader: passthrough,
  AlertDialogTitle: passthrough,
  AlertDialogDescription: passthrough,
  AlertDialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  DatePicker: datePickerStub,
}

const sampleLetter: IncomingLetter = {
  id: 'inc-1',
  agendaYear: 2026,
  agendaNumber: 7,
  originLetterNumber: '421.3/012/DISDIK/2026',
  letterDate: '2026-12-05',
  receivedDate: '2026-12-07',
  senderName: 'Dinas Pendidikan Kab. Garut',
  subject: 'Undangan Rapat Koordinasi',
  urgency: 'URGENT',
  summary: 'Mohon dihadiri kepala madrasah.',
  fileStorageKey: 'incoming/inc-1.png',
  fileOriginalName: 'scan-surat.png',
  fileMimeType: 'image/png',
  fileSizeBytes: 24576,
  dispositionStatus: 'PENDING',
  dispositions: [
    {
      id: 'disp-1',
      incomingLetterId: 'inc-1',
      assigneeUserId: '11111111-1111-4111-8111-111111111111',
      assigneeNameSnapshot: 'Ahmad Fauzi',
      assigneePositionSnapshot: 'Wakamad Kesiswaan',
      instruction: 'Hadiri rapat sesuai jadwal.',
      dueDate: '2026-12-10',
      status: 'PENDING',
      completionNote: null,
      assignedById: 'user-admin',
      updatedById: null,
      completedAt: null,
      createdAt: '2026-12-07T00:00:00.000Z',
      updatedAt: '2026-12-07T00:00:00.000Z',
    },
  ],
  createdById: 'user-admin',
  updatedById: null,
  createdAt: '2026-12-07T00:00:00.000Z',
  updatedAt: '2026-12-07T00:00:00.000Z',
}

function mountDetailView() {
  return mount(IncomingDetailView, {
    global: {
      stubs,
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

describe('IncomingDetailView', () => {
  let nextBlobId = 0
  let revokeSpy: ReturnType<typeof vi.spyOn>

  beforeEach(() => {
    vi.clearAllMocks()
    nextBlobId = 0
    if (typeof URL.createObjectURL !== 'function') {
      Object.defineProperty(URL, 'createObjectURL', {
        writable: true,
        configurable: true,
        value: () => 'blob:mock',
      })
    }
    if (typeof URL.revokeObjectURL !== 'function') {
      Object.defineProperty(URL, 'revokeObjectURL', {
        writable: true,
        configurable: true,
        value: () => undefined,
      })
    }
    vi.spyOn(URL, 'createObjectURL').mockImplementation(
      () => `blob:scan-${++nextBlobId}`,
    )
    revokeSpy = vi
      .spyOn(URL, 'revokeObjectURL')
      .mockImplementation(() => undefined)
    vi.mocked(incomingService.searchEmployees).mockResolvedValue({
      items: [],
      degraded: false,
    })
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('displays metadata, renders authenticated image preview, and revokes blob URL on unmount', async () => {
    held.codes = ['correspondence-incoming.read']
    vi.mocked(incomingService.getById).mockResolvedValue(sampleLetter)
    vi.mocked(incomingService.downloadFile).mockResolvedValue(
      new Blob(['png-bytes'], { type: 'image/png' }),
    )

    const wrapper = mountDetailView()
    await flushPromises()

    expect(wrapper.text()).toContain('007/2026')
    expect(wrapper.text()).toContain('421.3/012/DISDIK/2026')
    expect(wrapper.text()).toContain('Dinas Pendidikan Kab. Garut')
    expect(wrapper.text()).toContain('Undangan Rapat Koordinasi')
    expect(wrapper.text()).toContain('Segera')
    expect(wrapper.find('[data-testid="incoming-scan-image"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="edit-incoming-button"]').exists()).toBe(
      false,
    )
    expect(
      wrapper.find('[data-testid="delete-incoming-button"]').exists(),
    ).toBe(false)
    expect(
      wrapper.find('[data-testid="add-disposition-button"]').exists(),
    ).toBe(false)

    wrapper.unmount()
    expect(revokeSpy).toHaveBeenCalledWith('blob:scan-1')
  })

  it('renders PDF preview iframe for application/pdf scan files', async () => {
    held.codes = ['correspondence-incoming.read']
    vi.mocked(incomingService.getById).mockResolvedValue({
      ...sampleLetter,
      fileStorageKey: 'incoming/inc-1.pdf',
      fileOriginalName: 'scan-surat.pdf',
      fileMimeType: 'application/pdf',
    })
    vi.mocked(incomingService.downloadFile).mockResolvedValue(
      new Blob(['%PDF-1.4'], { type: 'application/pdf' }),
    )

    const wrapper = mountDetailView()
    await flushPromises()

    const pdfFrame = wrapper.find('[data-testid="incoming-scan-pdf"]')
    expect(pdfFrame.exists()).toBe(true)
    expect(pdfFrame.attributes('src')).toBe('blob:scan-1')
    wrapper.unmount()
  })

  it('allows manager to assign disposition with degraded manual fallback and update status on behalf of assignee', async () => {
    held.codes = [
      'correspondence-incoming.read',
      'correspondence-dispositions.manage',
    ]
    const firstDisposition = sampleLetter.dispositions[0]
    expect(firstDisposition).toBeDefined()
    if (!firstDisposition) return

    vi.mocked(incomingService.getById).mockResolvedValue(sampleLetter)
    vi.mocked(incomingService.downloadFile).mockResolvedValue(
      new Blob(['png'], { type: 'image/png' }),
    )
    vi.mocked(incomingService.searchEmployees).mockResolvedValue({
      items: [],
      degraded: true,
    })
    vi.mocked(incomingService.createDisposition).mockResolvedValueOnce({
      ...firstDisposition,
      id: 'disp-2',
      assigneeUserId: '22222222-2222-4222-8222-222222222222',
      assigneeNameSnapshot: 'Budi Santoso',
      assigneePositionSnapshot: 'Bendahara',
      instruction: 'Siapkan anggaran rapat.',
    })
    vi.mocked(incomingService.updateDisposition).mockResolvedValueOnce({
      ...firstDisposition,
      status: 'COMPLETED',
      completionNote: 'Sudah dihadiri oleh Wakamad.',
      completedAt: '2026-12-08T08:00:00.000Z',
    })

    const wrapper = mountDetailView()
    await flushPromises()

    await wrapper.get('[data-testid="add-disposition-button"]').trigger('click')
    await flushPromises()

    expect(
      wrapper.find('[data-testid="employee-lookup-degraded-alert"]').exists(),
    ).toBe(true)

    await wrapper
      .get('input[name="assigneeUserId"]')
      .setValue('22222222-2222-4222-8222-222222222222')
    await wrapper.get('input[name="assigneeName"]').setValue('Budi Santoso')
    await wrapper.get('input[name="assigneePosition"]').setValue('Bendahara')
    await wrapper
      .get('textarea[name="instruction"]')
      .setValue('Siapkan anggaran rapat.')

    await wrapper
      .get('[data-testid="disposition-form-dialog"] form')
      .trigger('submit')
    await flushPromises()

    expect(incomingService.createDisposition).toHaveBeenCalledWith('inc-1', {
      assigneeUserId: '22222222-2222-4222-8222-222222222222',
      assigneeName: 'Budi Santoso',
      assigneePosition: 'Bendahara',
      instruction: 'Siapkan anggaran rapat.',
      dueDate: null,
    })

    await wrapper
      .get('[data-testid="disposition-status-button-disp-1"]')
      .trigger('click')
    await flushPromises()

    const statusSelect = wrapper
      .get('[data-testid="disposition-status-dialog"]')
      .findComponent(selectStub)
    statusSelect.vm.$emit('update:modelValue', 'COMPLETED')
    await wrapper
      .get('textarea[name="completionNote"]')
      .setValue('Sudah dihadiri oleh Wakamad.')
    await wrapper
      .get('[data-testid="disposition-status-dialog"] form')
      .trigger('submit')
    await flushPromises()

    expect(incomingService.updateDisposition).toHaveBeenCalledWith('disp-1', {
      status: 'COMPLETED',
      completionNote: 'Sudah dihadiri oleh Wakamad.',
    })
    wrapper.unmount()
  })

  it('assigns disposition via employee lookup and supports deleting incoming letter when permitted', async () => {
    held.codes = [
      'correspondence-incoming.read',
      'correspondence-incoming.update',
      'correspondence-incoming.delete',
      'correspondence-dispositions.manage',
    ]
    const firstDisposition = sampleLetter.dispositions[0]
    expect(firstDisposition).toBeDefined()
    if (!firstDisposition) return

    vi.mocked(incomingService.getById).mockResolvedValue(sampleLetter)
    vi.mocked(incomingService.downloadFile).mockResolvedValue(
      new Blob(['png'], { type: 'image/png' }),
    )
    vi.mocked(incomingService.searchEmployees).mockResolvedValue({
      items: [
        {
          id: 'emp-1',
          userId: '33333333-3333-4333-8333-333333333333',
          name: 'Drs. Hasanuddin',
          nip: '197001012000011001',
          positions: ['Kepala Tata Usaha'],
        },
      ],
      degraded: false,
    })
    vi.mocked(incomingService.createDisposition).mockResolvedValueOnce({
      ...firstDisposition,
      id: 'disp-3',
      assigneeUserId: '33333333-3333-4333-8333-333333333333',
      assigneeNameSnapshot: 'Drs. Hasanuddin',
      assigneePositionSnapshot: 'Kepala Tata Usaha',
      instruction: 'Koordinasikan ruang rapat.',
    })
    vi.mocked(incomingService.remove).mockResolvedValueOnce(undefined)

    const wrapper = mountDetailView()
    await flushPromises()

    expect(wrapper.find('[data-testid="edit-incoming-button"]').exists()).toBe(
      true,
    )
    expect(
      wrapper.find('[data-testid="delete-incoming-button"]').exists(),
    ).toBe(true)

    await wrapper.get('[data-testid="add-disposition-button"]').trigger('click')
    await flushPromises()

    await wrapper.get('[data-testid="select-assignee-emp-1"]').trigger('click')
    await wrapper
      .get('textarea[name="instruction"]')
      .setValue('Koordinasikan ruang rapat.')
    await wrapper
      .get('[data-testid="disposition-form-dialog"] form')
      .trigger('submit')
    await flushPromises()

    expect(incomingService.createDisposition).toHaveBeenCalledWith('inc-1', {
      assigneeUserId: '33333333-3333-4333-8333-333333333333',
      assigneeName: 'Drs. Hasanuddin',
      assigneePosition: 'Kepala Tata Usaha',
      instruction: 'Koordinasikan ruang rapat.',
      dueDate: null,
    })

    await wrapper.get('[data-testid="delete-incoming-button"]').trigger('click')
    await flushPromises()
    await wrapper
      .get('[data-testid="confirm-delete-incoming"]')
      .trigger('click')
    await flushPromises()

    expect(incomingService.remove).toHaveBeenCalledWith('inc-1')
    expect(mockRouterPush).toHaveBeenCalledWith('/incoming')
    wrapper.unmount()
  })

  it('reloads scan preview only once when uploading a replacement scan file', async () => {
    held.codes = [
      'correspondence-incoming.read',
      'correspondence-incoming.update',
    ]
    const updatedLetter: IncomingLetter = {
      ...sampleLetter,
      fileStorageKey: 'incoming/inc-2.png',
      fileOriginalName: 'scan-baru.png',
      updatedAt: '2026-12-08T09:00:00.000Z',
    }
    vi.mocked(incomingService.getById)
      .mockResolvedValueOnce(sampleLetter)
      .mockResolvedValue(updatedLetter)
    vi.mocked(incomingService.downloadFile).mockResolvedValue(
      new Blob(['png'], { type: 'image/png' }),
    )
    vi.mocked(incomingService.uploadFile).mockResolvedValueOnce(updatedLetter)

    const wrapper = mountDetailView()
    await flushPromises()
    expect(incomingService.downloadFile).toHaveBeenCalledTimes(1)

    const fileInput = wrapper
      .get('[data-testid="incoming-scan-card"]')
      .get('input[type="file"]')
    const pngFile = new File(['png-2'], 'scan-baru.png', { type: 'image/png' })
    Object.defineProperty(fileInput.element, 'files', {
      value: [pngFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()

    expect(incomingService.uploadFile).toHaveBeenCalledTimes(1)
    expect(incomingService.downloadFile).toHaveBeenCalledTimes(2)
    wrapper.unmount()
  })
})
