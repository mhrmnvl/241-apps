import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { resetOutageNotifications } from '@mts241alikhlash/web-shared/utils/notify-outage'
import { useExamPackageStore } from '../stores/examPackageStore'
import { examPackageService } from './examPackageService'

const {
  createPackage,
  renamePackage,
  copyPackage,
  deletePackage,
  getPackage,
  getPackages,
  getSubjects,
  getGrades,
  error,
} = vi.hoisted(() => ({
  createPackage: vi.fn(),
  renamePackage: vi.fn(),
  copyPackage: vi.fn(),
  deletePackage: vi.fn(),
  getPackage: vi.fn(),
  getPackages: vi.fn(),
  getSubjects: vi.fn(),
  getGrades: vi.fn(),
  error: vi.fn(),
}))
vi.mock('../api/examPackageApi', () => ({
  examPackageApi: {
    createPackage,
    renamePackage,
    copyPackage,
    deletePackage,
    getPackage,
    getPackages,
  },
}))
vi.mock('@/features/lookup/subject', () => ({
  subjectApi: { getSubjects },
}))
vi.mock('@/features/exam-bank/api/examBankApi', () => ({
  examBankApi: { getGrades },
}))
vi.mock('vue-sonner', () => ({ toast: { success: vi.fn(), error } }))

const refused = (status: number, message: string) => ({
  isAxiosError: true,
  response: { status, data: { statusCode: status, message, data: null } },
})

describe('examPackageService', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
    resetOutageNotifications()
  })

  it('loads all pages of subjects and grades within the 100-row cap', async () => {
    getSubjects.mockImplementation(({ page }: { page: number }) =>
      Promise.resolve({
        data:
          page === 1
            ? Array.from({ length: 100 }, (_, i) => ({
                id: `s${i + 1}`,
                name: `Mapel ${i + 1}`,
              }))
            : [{ id: 's101', name: 'Mapel 101' }],
        meta: { total: 101, page, limit: 100 },
      }),
    )
    getGrades.mockResolvedValue({
      data: [{ id: 'g7', level: 7, name: 'VII' }],
      meta: { total: 1, page: 1, limit: 100 },
    })

    await examPackageService.loadReferences()

    const store = useExamPackageStore()
    expect(store.subjects).toHaveLength(101)
    expect(store.grades).toHaveLength(1)
    expect(getSubjects).toHaveBeenCalledWith({ page: 1, limit: 100 })
    expect(getSubjects).toHaveBeenCalledWith({ page: 2, limit: 100 })
  })

  it('hands the server message of a refused rename to the caller', async () => {
    renamePackage.mockRejectedValue(
      refused(409, 'Paket berstatus LOCKED dan tidak bisa diubah'),
    )

    const result = await examPackageService.rename('p1', 'ASAS')

    expect(result).toEqual({
      success: false,
      error: 'Paket berstatus LOCKED dan tidak bisa diubah',
      status: 409,
    })
  })

  it('returns the package a change leaves behind', async () => {
    createPackage.mockResolvedValue({ id: 'p9' })

    const result = await examPackageService.create({
      title: 'ASTS',
      subjectId: 's1',
      gradeId: 'g1',
    })

    expect(result).toEqual({ success: true, data: { id: 'p9' } })
  })

  it('merges the approved and the scheduled packages of a subject and grade by title', async () => {
    getPackages.mockImplementation(({ status }: { status: string }) =>
      Promise.resolve({
        data:
          status === 'APPROVED'
            ? [{ id: 'a', title: 'Ujian Akhir' }]
            : [{ id: 'b', title: 'Bank' }],
        meta: { total: 1, page: 1, limit: 100 },
      }),
    )

    const sources = await examPackageService.loadApprovedSources('s1', 'g1')

    expect(sources.map((row) => row.id)).toEqual(['b', 'a'])
    expect(getPackages).toHaveBeenCalledWith(
      expect.objectContaining({
        subjectId: 's1',
        gradeId: 'g1',
        status: 'LOCKED',
        limit: 100,
      }),
    )
  })

  it('shows the server message when a copy or delete is refused', async () => {
    copyPackage.mockRejectedValue(refused(404, 'Paket tidak ditemukan'))
    deletePackage.mockRejectedValue(
      refused(409, 'Paket yang sudah dijadwalkan tidak bisa dihapus'),
    )

    await examPackageService.copyPackage('p1')
    await examPackageService.deletePackage('p1')

    expect(error).toHaveBeenNthCalledWith(1, 'Paket tidak ditemukan')
    expect(error).toHaveBeenNthCalledWith(
      2,
      'Paket yang sudah dijadwalkan tidak bisa dihapus',
    )
  })

  it('answers null without a toast for a package that does not exist', async () => {
    getPackage.mockRejectedValue(refused(404, 'Paket tidak ditemukan'))

    expect(await examPackageService.loadPackage('p1')).toBeNull()
    expect(error).not.toHaveBeenCalled()
  })

  it('treats an id the server rejects as malformed like a missing package', async () => {
    getPackage.mockRejectedValue(
      refused(400, 'Validation failed (uuid is expected)'),
    )

    expect(await examPackageService.loadPackage('abc')).toBeNull()
    expect(error).not.toHaveBeenCalled()
  })

  it('shows a toast and throws when the package cannot be loaded', async () => {
    getPackage.mockRejectedValue(refused(503, 'academic down'))

    await expect(examPackageService.loadPackage('p1')).rejects.toBeDefined()
    expect(error).toHaveBeenCalledTimes(1)
    expect(error).toHaveBeenCalledWith(
      'Layanan sedang tidak tersedia',
      expect.objectContaining({ description: expect.any(String) }),
    )
  })
})
