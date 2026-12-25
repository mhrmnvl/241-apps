// @vitest-environment happy-dom
import { h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { studentScoreApi } from '../api/studentScoreApi'
import StudentScoreGradingView from './StudentScoreGradingView.vue'

const granted = new Set<string>()
const mockPush = vi.fn()

vi.mock('vue-router', () => ({
  useRoute: () => ({
    path: '/assessment/items/item-1/grade',
    params: { assessmentItemId: 'item-1' },
    query: {},
  }),
  useRouter: () => ({
    push: mockPush,
  }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...perms: string[]) => perms.some((perm) => granted.has(perm)),
  }),
}))

vi.mock('@mts241alikhlash/web-shared/composables/useBreadcrumbs', () => ({
  useBreadcrumbs: vi.fn(),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}))

vi.mock('../api/studentScoreApi', () => ({
  studentScoreApi: {
    getRoster: vi.fn(),
    bulkUpsertScores: vi.fn(),
    bulkUpsertAssignedScores: vi.fn(),
  },
}))

const mockedGetRoster = vi.mocked(studentScoreApi.getRoster)
const mockedBulkUpsert = vi.mocked(studentScoreApi.bulkUpsertScores)
const mockedBulkUpsertAssigned = vi.mocked(
  studentScoreApi.bulkUpsertAssignedScores,
)

function makeRoster() {
  return {
    assessmentItem: {
      id: 'item-1',
      name: 'UH 1 Aljabar',
      type: 'DAILY' as const,
      weight: 20,
      maxScore: 100,
    },
    items: [
      {
        enrollmentId: 'enr-1',
        nis: '241001',
        nisn: '0012345678',
        gender: 'MALE' as const,
        studentName: 'Ahmad Fauzi',
        scoreId: null,
        score: 88,
        adjustedScore: null,
        note: null,
      },
      {
        enrollmentId: 'enr-2',
        nis: '241002',
        nisn: '0012345679',
        gender: 'FEMALE' as const,
        studentName: 'Siti Aminah',
        scoreId: 'sc-2',
        score: 75,
        adjustedScore: 82,
        note: 'Remedial',
      },
    ],
  }
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(
    {
      render: () => h(TooltipProvider, null, () => h(StudentScoreGradingView)),
    },
    {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
        stubs: {
          DialogPortal: { template: '<div><slot /></div>' },
        },
      },
    },
  )
}

describe('StudentScoreGradingView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    granted.clear()
    mockedGetRoster.mockResolvedValue(makeRoster())
    mockedBulkUpsert.mockResolvedValue({ saved: 2 })
    mockedBulkUpsertAssigned.mockResolvedValue({ saved: 2 })
  })

  it('offers a retry instead of an empty score list when loading fails', async () => {
    granted.add('student-scores.manage')
    mockedGetRoster.mockRejectedValueOnce(new Error('offline'))
    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Nilai siswa belum bisa dimuat')
    await wrapper
      .findAll('button')
      .find((btn) => btn.text() === 'Coba lagi')!
      .trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('Ahmad Fauzi')
  })

  it('routes bulk save to /student-scores/bulk when student-scores.manage is granted', async () => {
    granted.add('student-scores.manage')
    const wrapper = mountView()
    await flushPromises()

    const saveTrigger = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')
    expect(saveTrigger).toBeDefined()
    await saveTrigger!.trigger('click')
    await flushPromises()

    const confirmButtons = wrapper
      .findAll('button')
      .filter((btn) => btn.text().trim() === 'Simpan')
    await confirmButtons[confirmButtons.length - 1].trigger('click')
    await flushPromises()

    expect(mockedBulkUpsert).toHaveBeenCalledWith({
      assessmentItemId: 'item-1',
      records: [
        { enrollmentId: 'enr-1', score: 88, note: undefined },
        { enrollmentId: 'enr-2', adjustedScore: 82, note: 'Remedial' },
      ],
    })
    expect(mockedBulkUpsertAssigned).not.toHaveBeenCalled()
  })

  it('routes bulk save to /student-scores/assigned/bulk when only manage-assigned is granted', async () => {
    granted.add('student-scores.manage-assigned')
    const wrapper = mountView()
    await flushPromises()

    const saveTrigger = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')
    await saveTrigger!.trigger('click')
    await flushPromises()

    const confirmButtons = wrapper
      .findAll('button')
      .filter((btn) => btn.text().trim() === 'Simpan')
    await confirmButtons[confirmButtons.length - 1].trigger('click')
    await flushPromises()

    expect(mockedBulkUpsertAssigned).toHaveBeenCalledTimes(1)
    expect(mockedBulkUpsert).not.toHaveBeenCalled()
  })

  it('applies student note via Zod 4 note dialog', async () => {
    granted.add('student-scores.manage')
    const wrapper = mountView()
    await flushPromises()

    const addNoteBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Tambah'))
    expect(addNoteBtn).toBeDefined()
    await addNoteBtn!.trigger('click')
    await flushPromises()

    const textarea = wrapper.find('textarea')
    expect(textarea.exists()).toBe(true)
    await textarea.setValue('Sangat aktif di kelas')
    await wrapper.find('form').trigger('submit')
    await flushPromises()

    expect(wrapper.text()).toContain('Sangat aktif di kelas')
  })

  it('navigates back to /exam-score for MIDTERM items and disables score/note editing when read-only', async () => {
    granted.add('student-scores.read')
    const roster = makeRoster()
    mockedGetRoster.mockResolvedValue({
      ...roster,
      assessmentItem: {
        ...roster.assessmentItem,
        type: 'MIDTERM',
      },
    })

    const wrapper = mountView()
    await flushPromises()

    const backBtn = wrapper.find('button[aria-label*="Kembali"]')
    expect(backBtn.exists()).toBe(true)
    await backBtn.trigger('click')
    expect(mockPush).toHaveBeenCalledWith(
      expect.objectContaining({ path: '/exam-score' }),
    )

    const scoreInputs = wrapper.findAll('input[type="number"]')
    expect(scoreInputs.length).toBeGreaterThan(0)
    for (const input of scoreInputs) {
      expect(input.attributes('disabled')).toBeDefined()
    }
    const addNoteBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Tambah'))
    expect(addNoteBtn).toBeUndefined()
  })

  it('preserves original exam score in adjustedScore for FINAL items and restores original when cleared', async () => {
    granted.add('student-scores.manage')
    mockedGetRoster.mockResolvedValue({
      assessmentItem: {
        id: 'item-sas',
        name: 'ASAS Matematika',
        type: 'FINAL',
        weight: 50,
        maxScore: 100,
      },
      items: [
        {
          enrollmentId: 'enr-1',
          nis: '241001',
          nisn: '0012345678',
          gender: 'MALE' as const,
          studentName: 'Ahmad Fauzi',
          scoreId: 'sc-1',
          score: 75.75,
          adjustedScore: null,
          note: null,
        },
        {
          enrollmentId: 'enr-2',
          nis: '241002',
          nisn: '0012345679',
          gender: 'FEMALE' as const,
          studentName: 'Siti Aminah',
          scoreId: null,
          score: null,
          adjustedScore: null,
          note: null,
        },
      ],
    })

    const wrapper = mountView()
    await flushPromises()

    const table = wrapper.find('table')
    const inputs = table.findAll('input[type="number"]')
    expect(inputs).toHaveLength(2)
    expect(inputs[0].attributes('placeholder')).toBe('75,75')
    expect(table.find('[aria-label="Nilai diubah"]').exists()).toBe(false)

    await inputs[0].setValue('85')
    await inputs[1].setValue('80')
    await flushPromises()

    expect(table.findAll('[aria-label="Nilai diubah"]')).toHaveLength(1)

    const saveTrigger = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')
    await saveTrigger!.trigger('click')
    await flushPromises()

    const confirmButtons = wrapper
      .findAll('button')
      .filter((btn) => btn.text().trim() === 'Simpan')
    await confirmButtons[confirmButtons.length - 1].trigger('click')
    await flushPromises()

    expect(mockedBulkUpsert).toHaveBeenCalledWith({
      assessmentItemId: 'item-1',
      records: [
        { enrollmentId: 'enr-1', adjustedScore: 85, note: '' },
        { enrollmentId: 'enr-2', score: 80, note: undefined },
      ],
    })

    await inputs[0].setValue('')
    await flushPromises()
    expect(table.find('[aria-label="Nilai diubah"]').exists()).toBe(false)
    expect(inputs[0].attributes('placeholder')).toBe('75,75')

    await inputs[0].setValue('75.75')
    await flushPromises()
    expect(table.find('[aria-label="Nilai diubah"]').exists()).toBe(false)
  })
})
