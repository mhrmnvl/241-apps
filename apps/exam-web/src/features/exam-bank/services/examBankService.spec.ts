// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { examBankService } from './examBankService'
import { useExamBankStore } from '../stores/examBankStore'

const {
  getScope,
  getGrades,
  getSubjects,
  importQuestions,
  previewImport,
  downloadTemplate,
} = vi.hoisted(() => ({
  getScope: vi.fn(),
  getGrades: vi.fn(),
  getSubjects: vi.fn(),
  importQuestions: vi.fn(),
  previewImport: vi.fn(),
  downloadTemplate: vi.fn(),
}))

vi.mock('../api/examBankApi', () => ({
  examBankApi: {
    getScope,
    getGrades,
    importQuestions,
    previewImport,
    downloadTemplate,
  },
}))
vi.mock('@/features/lookup/subject', () => ({
  subjectApi: { getSubjects },
}))
vi.mock('vue-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }))

const refused = (status: number, message: string) => ({
  isAxiosError: true,
  response: { status, data: { statusCode: status, message, data: null } },
})

describe('examBankService.loadReferences', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    setActivePinia(createPinia())
  })

  it('fetches all pages of subjects and grades with limit <= 100 when scope.all is true', async () => {
    getScope.mockResolvedValue({ all: true, employeeId: null, pairs: [] })
    getSubjects.mockImplementation(({ page }: { page?: number }) =>
      Promise.resolve({
        data: [{ id: `s-${page ?? 1}`, name: `Subject ${page ?? 1}` }],
        meta: { total: 120, page: page ?? 1, limit: 100 },
      }),
    )
    getGrades.mockResolvedValue({
      data: [{ id: 'g-1', isActive: true, level: 7, name: 'VII' }],
      meta: { total: 1, page: 1, limit: 100 },
    })

    await examBankService.loadReferences()

    const store = useExamBankStore()
    expect(getSubjects).toHaveBeenCalledWith({ page: 1, limit: 100 })
    expect(getSubjects).toHaveBeenCalledWith({ page: 2, limit: 100 })
    expect(getGrades).toHaveBeenCalledWith({ page: 1, limit: 100 })
    expect(store.subjects.map((s) => s.id)).toEqual(['s-1', 's-2'])
    expect(store.grades).toHaveLength(1)
  })
})

describe('examBankService.importQuestions', () => {
  beforeEach(() => vi.clearAllMocks())

  it('hands the server reason for a refused import to the page', async () => {
    importQuestions.mockRejectedValue(
      refused(409, 'Paket berstatus SUBMITTED dan tidak bisa diubah'),
    )

    const result = await examBankService.importQuestions({
      file: new File(['x'], 'soal.xlsx'),
      packageId: 'p1',
    })

    expect(result).toEqual({
      success: false,
      error: 'Paket berstatus SUBMITTED dan tidak bisa diubah',
    })
  })

  it('sends the file with the package id', async () => {
    importQuestions.mockResolvedValue({
      created: 1,
      questionIds: ['a'],
      errors: [],
    })

    await examBankService.importQuestions({
      file: new File(['x'], 'soal.xlsx'),
      packageId: 'p1',
    })

    expect(importQuestions.mock.calls[0][0]).toMatchObject({
      packageId: 'p1',
      confirmDuplicates: undefined,
    })
  })

  it('sends the duplicate confirmation when it is set', async () => {
    importQuestions.mockResolvedValue({
      created: 1,
      questionIds: [],
      errors: [],
    })

    await examBankService.importQuestions({
      file: new File(['x'], 'soal.xlsx'),
      packageId: 'p1',
      confirmDuplicates: true,
    })

    expect(importQuestions.mock.calls[0][0]).toMatchObject({
      confirmDuplicates: true,
    })
  })
})

describe('examBankService.previewImport', () => {
  beforeEach(() => vi.clearAllMocks())

  it('returns the preview for the file and package', async () => {
    const preview = { canSave: true, errors: [], duplicateRows: [] }
    previewImport.mockResolvedValue(preview)

    const result = await examBankService.previewImport({
      file: new File(['x'], 'soal.xlsx'),
      packageId: 'p1',
    })

    expect(result).toEqual({ success: true, data: preview })
    expect(previewImport.mock.calls[0][0]).toMatchObject({ packageId: 'p1' })
    expect(previewImport.mock.calls[0][0].file).toBeInstanceOf(File)
  })

  it('hands the server reason for a refused preview to the page', async () => {
    previewImport.mockRejectedValue(refused(400, 'Berkas tidak bisa dibaca'))

    const result = await examBankService.previewImport({
      file: new File(['x'], 'soal.xlsx'),
      packageId: 'p1',
    })

    expect(result).toEqual({
      success: false,
      error: 'Berkas tidak bisa dibaca',
    })
  })
})

describe('examBankService.downloadTemplate', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    URL.createObjectURL = vi.fn(() => 'blob:template')
    URL.revokeObjectURL = vi.fn()
  })

  it('downloads the vertical template under its own file name with the counts', async () => {
    const blob = new Blob(['x'])
    downloadTemplate.mockResolvedValue(blob)
    const counts = {
      multipleChoice: 18,
      multipleResponse: 10,
      trueFalse: 10,
      shortAnswer: 0,
      essay: 5,
    }
    const click = vi
      .spyOn(HTMLAnchorElement.prototype, 'click')
      .mockImplementation(function (this: HTMLAnchorElement) {
        expect(this.download).toBe('template-soal-vertikal.docx')
      })

    await examBankService.downloadTemplate('docx', {
      layout: 'vertical',
      counts,
    })

    expect(downloadTemplate).toHaveBeenCalledWith('docx', {
      layout: 'vertical',
      counts,
    })
    expect(click).toHaveBeenCalledTimes(1)
    click.mockRestore()
  })
})
