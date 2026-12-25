// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell, DataTable } from '@mts241alikhlash/ui'
import { myDispositionsService } from '../services/myDispositionsService'
import type { MyDisposition } from '../types'
import MyDispositionsView from './MyDispositionsView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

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

vi.mock('../services/myDispositionsService', () => ({
  myDispositionsService: {
    list: vi.fn(),
    getById: vi.fn(),
    update: vi.fn(),
    downloadIncomingFile: vi.fn(),
  },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})
const selectStub = defineComponent({
  name: 'SelectStub',
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div :data-model-value="modelValue"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const samplePendingDisposition: MyDisposition = {
  id: 'disp-1',
  incomingLetterId: 'inc-1',
  assigneeUserId: 'staff-1',
  assigneeNameSnapshot: 'Ahmad Fauzi',
  assigneePositionSnapshot: 'Wakamad Kesiswaan',
  instruction: 'Hadiri rapat koordinasi di kantor dinas.',
  dueDate: '2026-12-12',
  status: 'PENDING',
  completionNote: null,
  assignedById: 'kepala-1',
  updatedById: null,
  completedAt: null,
  createdAt: '2026-12-07T00:00:00.000Z',
  updatedAt: '2026-12-07T00:00:00.000Z',
  incomingLetter: {
    id: 'inc-1',
    agendaYear: 2026,
    agendaNumber: 7,
    originLetterNumber: '421.3/012/DISDIK/2026',
    letterDate: '2026-12-05',
    receivedDate: '2026-12-07',
    senderName: 'Dinas Pendidikan Kab. Garut',
    subject: 'Undangan Rapat Koordinasi',
    urgency: 'URGENT',
    summary: 'Mohon dihadiri kepala madrasah atau perwakilan.',
    fileStorageKey: 'incoming/inc-1.pdf',
    fileOriginalName: 'undangan-rapat.pdf',
    fileMimeType: 'application/pdf',
    fileSizeBytes: 18432,
  },
}

const sampleDoneDisposition: MyDisposition = {
  id: 'disp-2',
  incomingLetterId: 'inc-2',
  assigneeUserId: 'staff-1',
  assigneeNameSnapshot: 'Ahmad Fauzi',
  assigneePositionSnapshot: 'Wakamad Kesiswaan',
  instruction: 'Arsipkan surat edaran semester.',
  dueDate: null,
  status: 'COMPLETED',
  completionNote: 'Sudah diarsipkan ke folder kesiswaan.',
  assignedById: 'kepala-1',
  updatedById: 'staff-1',
  completedAt: '2026-12-08T00:00:00.000Z',
  createdAt: '2026-12-06T00:00:00.000Z',
  updatedAt: '2026-12-08T00:00:00.000Z',
  incomingLetter: {
    id: 'inc-2',
    agendaYear: 2026,
    agendaNumber: 5,
    originLetterNumber: 'B-10/Kemenag/2026',
    letterDate: '2026-12-04',
    receivedDate: '2026-12-06',
    senderName: 'Kemenag Kab. Garut',
    subject: 'Edaran Persiapan UAS',
    urgency: 'NORMAL',
    summary: null,
    fileStorageKey: null,
    fileOriginalName: null,
    fileMimeType: null,
    fileSizeBytes: null,
  },
}

async function mountView(initialUrl = '/my-dispositions') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/my-dispositions',
        name: 'correspondence-my-dispositions',
        component: MyDispositionsView,
      },
    ],
  })
  await router.push(initialUrl)
  await router.isReady()

  const wrapper = mount(MyDispositionsView, {
    global: {
      stubs,
      plugins: [
        router,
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
  await flushPromises()
  return { wrapper, router }
}

describe('MyDispositionsView', () => {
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
      () => `blob:my-disp-${++nextBlobId}`,
    )
    revokeSpy = vi
      .spyOn(URL, 'revokeObjectURL')
      .mockImplementation(() => undefined)
    vi.mocked(myDispositionsService.list).mockResolvedValue({
      data: [samplePendingDisposition, sampleDoneDisposition],
      meta: { total: 2, page: 1, limit: 50 },
    })
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('displays assigned dispositions with incoming letter metadata, completion note, and hides update triggers without update-own', async () => {
    held.codes = ['correspondence-dispositions.read-own']
    const { wrapper } = await mountView()

    expect(myDispositionsService.list).toHaveBeenCalledWith({
      page: 1,
      limit: 50,
      status: undefined,
      search: undefined,
    })

    const text = wrapper.text()
    expect(text).toContain('007/2026')
    expect(text).toContain('421.3/012/DISDIK/2026')
    expect(text).toContain('Dinas Pendidikan Kab. Garut')
    expect(text).toContain('Undangan Rapat Koordinasi')
    expect(text).toContain('Segera')
    expect(text).toContain('Hadiri rapat koordinasi di kantor dinas.')
    expect(text).toContain('Menunggu')
    expect(text).toContain('Sudah diarsipkan ke folder kesiswaan.')
    expect(text).toContain('Selesai')

    const cells = wrapper.findAllComponents(ActionCell)
    expect(cells.length).toBeGreaterThanOrEqual(2)
    for (const cell of cells) {
      expect(cell.props('hideEdit')).toBe(true)
      expect(cell.props('hideDelete')).toBe(true)
    }

    cells[0]?.vm.$emit('view')
    await flushPromises()
    expect(
      wrapper
        .find('[data-testid="my-disposition-detail-update-button"]')
        .exists(),
    ).toBe(false)
    wrapper.unmount()
  })

  it('opens authenticated incoming scan preview and revokes object URL on dialog close', async () => {
    held.codes = [
      'correspondence-dispositions.read-own',
      'correspondence-dispositions.update-own',
    ]
    vi.mocked(myDispositionsService.downloadIncomingFile).mockResolvedValue(
      new Blob(['%PDF-1.4'], { type: 'application/pdf' }),
    )

    const { wrapper } = await mountView()

    const cells = wrapper.findAllComponents(ActionCell)
    cells[0]?.vm.$emit('view')
    await flushPromises()

    expect(myDispositionsService.downloadIncomingFile).toHaveBeenCalledWith(
      'disp-1',
    )
    const pdfFrame = wrapper.find('[data-testid="my-disposition-scan-pdf"]')
    expect(pdfFrame.exists()).toBe(true)
    expect(pdfFrame.attributes('src')).toBe('blob:my-disp-1')

    await wrapper
      .get('[data-testid="my-disposition-detail-close-button"]')
      .trigger('click')
    await flushPromises()
    expect(revokeSpy).toHaveBeenCalledWith('blob:my-disp-1')

    wrapper.unmount()
  })

  it('revokes object URL on unmount if preview dialog remains open', async () => {
    held.codes = ['correspondence-dispositions.read-own']
    vi.mocked(myDispositionsService.downloadIncomingFile).mockResolvedValue(
      new Blob(['png'], { type: 'image/png' }),
    )
    vi.mocked(myDispositionsService.list).mockResolvedValue({
      data: [
        {
          ...samplePendingDisposition,
          incomingLetter: {
            ...samplePendingDisposition.incomingLetter,
            fileMimeType: 'image/png',
            fileOriginalName: 'scan.png',
          },
        },
      ],
      meta: { total: 1, page: 1, limit: 50 },
    })

    const { wrapper } = await mountView()

    const cell = wrapper.findComponent(ActionCell)
    cell.vm.$emit('view')
    await flushPromises()

    expect(
      wrapper.find('[data-testid="my-disposition-scan-image"]').exists(),
    ).toBe(true)
    wrapper.unmount()
    expect(revokeSpy).toHaveBeenCalledWith('blob:my-disp-1')
  })

  it('submits status transition and completionNote when user holds update-own', async () => {
    held.codes = [
      'correspondence-dispositions.read-own',
      'correspondence-dispositions.update-own',
    ]
    vi.mocked(myDispositionsService.update).mockResolvedValueOnce({
      ...samplePendingDisposition,
      status: 'COMPLETED',
      completionNote: 'Rapat sudah dihadiri dan notulen tersimpan.',
      completedAt: '2026-12-08T10:00:00.000Z',
    })

    const { wrapper } = await mountView()

    const cells = wrapper.findAllComponents(ActionCell)
    expect(cells[0]?.props('hideEdit')).toBe(false)
    cells[0]?.vm.$emit('edit')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="disposition-status-dialog"]')
    const statusSelect = dialog.findComponent(selectStub)
    statusSelect.vm.$emit('update:modelValue', 'COMPLETED')
    await wrapper
      .get('textarea[name="completionNote"]')
      .setValue('Rapat sudah dihadiri dan notulen tersimpan.')
    await dialog.find('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(myDispositionsService.update).toHaveBeenCalledWith('disp-1', {
      status: 'COMPLETED',
      completionNote: 'Rapat sudah dihadiri dan notulen tersimpan.',
    })
    expect(
      wrapper.find('[data-testid="disposition-status-dialog"]').exists(),
    ).toBe(false)
    wrapper.unmount()
  })

  it('supports IN_PROGRESS transition, error feedback without unhandled rejections, and direct scan download', async () => {
    held.codes = [
      'correspondence-dispositions.read-own',
      'correspondence-dispositions.update-own',
    ]
    const unhandled: unknown[] = []
    const onUnhandled = (reason: unknown) => {
      unhandled.push(reason)
    }
    process.on('unhandledRejection', onUnhandled)

    vi.mocked(myDispositionsService.update)
      .mockRejectedValueOnce({
        response: { status: 400, data: { message: ['Catatan wajib diisi'] } },
      })
      .mockResolvedValueOnce({
        ...samplePendingDisposition,
        status: 'IN_PROGRESS',
        completionNote: 'Sedang koordinasi dengan panitia.',
      })
    vi.mocked(myDispositionsService.downloadIncomingFile).mockResolvedValue(
      new Blob(['%PDF-1.4'], { type: 'application/pdf' }),
    )

    try {
      const { wrapper } = await mountView()

      const firstCell = wrapper.findComponent(ActionCell)
      const items = firstCell.props('items') as {
        label: string
        onClick: () => void
      }[]
      const downloadItem = items.find((item) => item.label === 'Unduh Scan')
      expect(downloadItem).toBeDefined()
      downloadItem?.onClick()
      await flushPromises()
      expect(myDispositionsService.downloadIncomingFile).toHaveBeenCalledWith(
        'disp-1',
      )

      firstCell.vm.$emit('edit')
      await flushPromises()

      const dialog = wrapper.get('[data-testid="disposition-status-dialog"]')
      const statusSelect = dialog.findComponent(selectStub)
      statusSelect.vm.$emit('update:modelValue', 'IN_PROGRESS')
      await wrapper
        .get('textarea[name="completionNote"]')
        .setValue('Sedang koordinasi dengan panitia.')
      await dialog.find('form').trigger('submit')
      await new Promise((resolve) => setTimeout(resolve, 30))
      await flushPromises()

      expect(dialog.find('[role="alert"]').text()).toContain(
        'Catatan wajib diisi',
      )
      expect(unhandled).toHaveLength(0)

      await dialog.find('form').trigger('submit')
      await new Promise((resolve) => setTimeout(resolve, 30))
      await flushPromises()

      expect(myDispositionsService.update).toHaveBeenLastCalledWith('disp-1', {
        status: 'IN_PROGRESS',
        completionNote: 'Sedang koordinasi dengan panitia.',
      })
      expect(
        wrapper.find('[data-testid="disposition-status-dialog"]').exists(),
      ).toBe(false)
      wrapper.unmount()
    } finally {
      process.off('unhandledRejection', onUnhandled)
    }
  })

  it('syncs filters with URL query via useQueryState and resets page to 1 on filter or pageSize change', async () => {
    held.codes = ['correspondence-dispositions.read-own']
    const { wrapper, router } = await mountView(
      '/my-dispositions?page=3&limit=25&status=PENDING&search=rapat',
    )

    expect(myDispositionsService.list).toHaveBeenCalledWith({
      page: 3,
      limit: 25,
      status: 'PENDING',
      search: 'rapat',
    })

    const statusFilter = wrapper.findComponent(selectStub)
    statusFilter.vm.$emit('update:modelValue', 'IN_PROGRESS')
    await flushPromises()

    expect(router.currentRoute.value.query.status).toBe('IN_PROGRESS')
    expect(router.currentRoute.value.query.page).toBeUndefined()
    expect(myDispositionsService.list).toHaveBeenLastCalledWith(
      expect.objectContaining({
        page: 1,
        limit: 25,
        status: 'IN_PROGRESS',
        search: 'rapat',
      }),
    )

    const dataTable = wrapper.findComponent(DataTable)
    dataTable.vm.$emit('update:page', 2)
    await flushPromises()
    expect(router.currentRoute.value.query.page).toBe('2')
    expect(myDispositionsService.list).toHaveBeenLastCalledWith(
      expect.objectContaining({ page: 2 }),
    )

    dataTable.vm.$emit('update:page-size', 25)
    await flushPromises()
    expect(router.currentRoute.value.query.limit).toBe('25')
    expect(router.currentRoute.value.query.page).toBeUndefined()
    expect(myDispositionsService.list).toHaveBeenLastCalledWith(
      expect.objectContaining({ page: 1, limit: 25 }),
    )
    wrapper.unmount()
  })
})
