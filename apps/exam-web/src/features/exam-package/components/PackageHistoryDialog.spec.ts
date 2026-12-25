// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import PackageHistoryDialog from './PackageHistoryDialog.vue'
import type { ExamPackageSummary, ExamPackageView } from '../types'

const { loadPackage } = vi.hoisted(() => ({
  loadPackage: vi.fn(),
}))

vi.mock('../services/examPackageService', () => ({
  examPackageService: { loadPackage },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const button = defineComponent({
  props: { variant: String, size: String },
  template: '<button type="button"><slot /></button>',
})

const stubs = {
  Dialog: passthrough,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  Alert: passthrough,
  AlertDescription: passthrough,
  Button: button,
}

const summary: ExamPackageSummary = {
  id: 'p1',
  title: 'ASTS Matematika Kelas 7',
  subjectId: 'math',
  gradeId: 'g7',
  status: 'RETURNED',
  lockedAt: null,
  createdById: 'u1',
  createdAt: '2026-10-30T00:00:00.000Z',
  updatedAt: '2026-10-30T02:15:00.000Z',
  itemCount: 12,
}

const detail = (overrides: Partial<ExamPackageView> = {}): ExamPackageView => ({
  id: 'p1',
  title: 'ASTS Matematika Kelas 7',
  subjectId: 'math',
  gradeId: 'g7',
  status: 'RETURNED',
  lockedAt: null,
  createdById: 'u1',
  createdAt: '2026-10-30T00:00:00.000Z',
  updatedAt: '2026-10-30T02:15:00.000Z',
  items: [],
  reviews: [
    {
      id: 'r1',
      action: 'SUBMIT',
      byUserId: 'u1',
      note: null,
      questionNotes: [],
      createdAt: '2026-10-29T01:00:00.000Z',
    },
    {
      id: 'r2',
      action: 'RETURN',
      byUserId: 'u9',
      note: 'Perbaiki soal nomor 2',
      questionNotes: [],
      createdAt: '2026-10-29T03:00:00.000Z',
    },
  ],
  ...overrides,
})

function mountDialog() {
  return mount(PackageHistoryDialog, {
    props: {
      open: true,
      pkg: summary,
      subjectName: 'Matematika',
      gradeName: 'Kelas 7',
    },
    global: { stubs },
  })
}

describe('PackageHistoryDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('loads and displays metadata, updated timestamp and review history', async () => {
    loadPackage.mockResolvedValue(detail())
    const wrapper = mountDialog()
    await flushPromises()

    expect(loadPackage).toHaveBeenCalledWith('p1')
    expect(wrapper.text()).toContain('ASTS Matematika Kelas 7')
    expect(wrapper.text()).toContain('Matematika')
    expect(wrapper.text()).toContain('Kelas 7')
    expect(wrapper.text()).toContain('Diperbarui')
    expect(wrapper.text()).toContain('Diajukan')
    expect(wrapper.text()).toContain('Dikembalikan')
    expect(wrapper.text()).toContain('Perbaiki soal nomor 2')
    wrapper.unmount()
  })

  it('shows empty review message when package has no reviews yet', async () => {
    loadPackage.mockResolvedValue(detail({ status: 'DRAFT', reviews: [] }))
    const wrapper = mountDialog()
    await flushPromises()

    expect(wrapper.text()).toContain('Belum ada riwayat tinjauan.')
    wrapper.unmount()
  })

  it('offers a retry when loading review history fails', async () => {
    loadPackage.mockRejectedValueOnce(new Error('network'))
    const wrapper = mountDialog()
    await flushPromises()

    expect(wrapper.text()).toContain('Riwayat tinjauan belum bisa dimuat')

    loadPackage.mockResolvedValueOnce(
      detail({ status: 'APPROVED', reviews: [] }),
    )
    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()

    expect(loadPackage).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).toContain('Belum ada riwayat tinjauan.')
    wrapper.unmount()
  })
})
