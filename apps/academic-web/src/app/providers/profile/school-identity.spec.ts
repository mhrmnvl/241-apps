// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import {
  academicClient,
  employeeClient,
  studentClient,
} from '@/shared/api/clients'
import { schoolIdentityProvider } from './school-identity'

const okResponse = () => new Response(null, { status: 200 })

describe('schoolIdentityProvider', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
  })

  it('returns null without calling APIs when viewing another user profile', async () => {
    const studentSpy = vi.spyOn(studentClient, 'GET')
    const employeeSpy = vi.spyOn(employeeClient, 'GET')
    const academicSpy = vi.spyOn(academicClient, 'GET')

    const result = await schoolIdentityProvider({
      isOwnProfile: false,
    })

    expect(result).toBeNull()
    expect(studentSpy).not.toHaveBeenCalled()
    expect(employeeSpy).not.toHaveBeenCalled()
    expect(academicSpy).not.toHaveBeenCalled()
  })

  it('loads classroom and nested supervisor name for student holding classrooms.read-own without students.read', async () => {
    const store = useAuthStore()
    store.setUser({
      id: 'student-user-1',
      username: '241001',
      isActive: true,
      name: 'Ahmad Siswa',
      roles: [],
      permissions: ['classrooms.read-own', 'schedules.read-own'],
    })

    const studentSpy = vi.spyOn(studentClient, 'GET').mockResolvedValue({
      data: {
        statusCode: 200,
        message: 'ok',
        data: {
          classroom: {
            id: 'cls-1',
            academicYearId: 'ay-1',
            gradeId: 'grade-7',
            code: '7A',
            displayName: 'VII-A',
            grade: { id: 'grade-7', name: 'Kelas VII', level: 7 },
          },
          supervisor: {
            id: 'sup-1',
            classroomId: 'cls-1',
            semesterId: 'sem-1',
            employeeId: 'emp-1',
            employee: {
              id: 'emp-1',
              user: {
                id: 'usr-emp-1',
                username: 'ustadz.ali',
                isActive: true,
                profile: { name: 'Ustadz Ali' },
              },
            },
          },
          classmates: [],
          subjects: [],
        },
      },
      response: okResponse(),
    })
    const employeeSpy = vi.spyOn(employeeClient, 'GET')
    const academicSpy = vi.spyOn(academicClient, 'GET')

    const identity = await schoolIdentityProvider({
      isOwnProfile: true,
    })

    expect(studentSpy).toHaveBeenCalledWith('/students/me/classroom')
    expect(employeeSpy).not.toHaveBeenCalled()
    expect(academicSpy).not.toHaveBeenCalled()
    expect(identity).toEqual({
      className: 'VII-A',
      gradeLevel: 'Kelas VII',
      supervisorName: 'Ustadz Ali',
    })
  })

  it('loads employee details and teaching assignments for holder of students.read', async () => {
    const store = useAuthStore()
    store.setUser({
      id: 'staff-user-1',
      username: 'ustadz.budi',
      isActive: true,
      name: 'Ustadz Budi',
      roles: [],
      permissions: ['students.read', 'classrooms.read-own'],
    })

    const studentSpy = vi.spyOn(studentClient, 'GET')
    const employeeSpy = vi.spyOn(employeeClient, 'GET').mockResolvedValue({
      data: {
        statusCode: 200,
        message: 'ok',
        data: {
          id: 'emp-2',
          userId: 'staff-user-1',
          employmentTypeId: 'et-1',
          employmentType: {
            id: 'et-1',
            code: 'GTY',
            name: 'Guru Tetap Yayasan',
          },
          positions: [
            {
              id: 'ep-1',
              positionId: 'pos-1',
              isPrimary: true,
              hireDate: '2020-07-15',
              position: {
                id: 'pos-1',
                name: 'Guru Mata Pelajaran',
                code: null,
                isActive: true,
                category: { id: 'cat-1', name: 'Pendidik' },
              },
            },
            {
              id: 'ep-2',
              positionId: 'pos-2',
              isPrimary: false,
              hireDate: '2022-01-10',
              position: {
                id: 'pos-2',
                name: 'Wali Kelas',
                code: null,
                isActive: true,
                category: { id: 'cat-2', name: 'Tambahan' },
              },
            },
          ],
        },
      },
      response: okResponse(),
    })
    const academicSpy = vi.spyOn(academicClient, 'GET').mockResolvedValue({
      data: {
        statusCode: 200,
        message: 'ok',
        data: [
          {
            id: 'ta-1',
            subject: { id: 'sub-1', code: 'MTK', name: 'Matematika' },
          },
          {
            id: 'ta-2',
            subject: { id: 'sub-1', code: 'MTK', name: 'Matematika' },
          },
          {
            id: 'ta-3',
            subject: { id: 'sub-2', code: 'IPA', name: 'IPA' },
          },
        ],
        meta: { page: 1, limit: 100, total: 3 },
      },
      response: okResponse(),
    })

    const identity = await schoolIdentityProvider({
      isOwnProfile: true,
    })

    expect(studentSpy).not.toHaveBeenCalled()
    expect(employeeSpy).toHaveBeenCalledWith('/employees/me')
    expect(academicSpy).toHaveBeenCalledWith('/teaching-assignments/me', {
      params: { query: { page: 1, limit: 100 } },
    })
    expect(identity).toEqual({
      employmentStatus: 'Guru Tetap Yayasan',
      primaryPosition: 'Guru Mata Pelajaran',
      additionalDuties: 'Wali Kelas',
      positionCategory: 'Pendidik',
      hireDate: '15 Juli 2020',
      taughtSubjects: 'Matematika, IPA',
    })
  })

  it('returns null gracefully when employee and teaching assignment endpoints fail', async () => {
    const store = useAuthStore()
    store.setUser({
      id: 'staff-user-2',
      username: 'operator1',
      isActive: true,
      name: 'Operator',
      roles: [],
      permissions: ['students.read'],
    })

    vi.spyOn(employeeClient, 'GET').mockRejectedValue(new Error('404'))
    vi.spyOn(academicClient, 'GET').mockRejectedValue(new Error('403'))

    const identity = await schoolIdentityProvider({
      isOwnProfile: true,
    })

    expect(identity).toBeNull()
  })
})
