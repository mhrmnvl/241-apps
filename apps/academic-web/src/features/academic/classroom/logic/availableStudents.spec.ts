import { describe, expect, it } from 'vitest'
import type { StudentRosterItem } from '@/features/academic/shared/roster/rosterApi'
import type { ClassroomEnrollment, MyClassroom } from '../types'
import {
  filterAvailableStudents,
  resolveMyClassroomSupervisorName,
} from './availableStudents'

function makeStudent(id: string, name: string, nis: string): StudentRosterItem {
  return {
    id,
    userId: `u-${id}`,
    nis,
    nisn: `00${nis}`,
    status: 'ACTIVE',
    gradeId: 'g-7',
    enrollments: [{ classroom: { code: '7A' } }],
    user: {
      id: `u-${id}`,
      identifier: nis,
      isActive: true,
      profile: {
        name,
        gender: 'MALE',
      },
    },
  }
}

function makeEnrollment(studentId: string): ClassroomEnrollment {
  return {
    id: `enr-${studentId}`,
    studentId,
    classroomId: 'cls-1',
    semesterId: 'sem-1',
    enrolledAt: '2026-07-15T00:00:00Z',
    status: 'ACTIVE',
    student: {
      id: studentId,
      userId: `u-${studentId}`,
      nis: '1001',
      user: {
        id: `u-${studentId}`,
        identifier: '1001',
        isActive: true,
        profile: { name: 'Terdaftar' },
      },
    },
  }
}

describe('filterAvailableStudents', () => {
  it('excludes students already present in semester enrollments by studentId even when StudentDto.enrollments lacks semesterId', () => {
    const students = [
      makeStudent('s-2', 'Zaid', '1002'),
      makeStudent('s-1', 'Ahmad', '1001'),
      makeStudent('s-3', 'Budi', '1003'),
    ]
    const semesterEnrollments = [makeEnrollment('s-1')]

    const available = filterAvailableStudents(students, semesterEnrollments)

    expect(available.map((item) => item.id)).toEqual(['s-3', 's-2'])
  })

  it('returns all active students sorted by name when semester enrollments are empty', () => {
    const students = [
      makeStudent('s-2', 'Citra', '1002'),
      makeStudent('s-1', 'Aisyah', '1001'),
    ]

    expect(
      filterAvailableStudents(students, []).map((item) => item.id),
    ).toEqual(['s-1', 's-2'])
  })
})

describe('resolveMyClassroomSupervisorName', () => {
  it('reads nested supervisor.employee.user.profile.name safely', () => {
    const supervisor: MyClassroom['supervisor'] = {
      id: 'sup-1',
      classroomId: 'cls-1',
      employeeId: 'emp-1',
      semesterId: 'sem-1',
      employee: {
        id: 'emp-1',
        userId: 'u-emp-1',
        nip: '19800101',
        user: {
          id: 'u-emp-1',
          identifier: '19800101',
          isActive: true,
          profile: { name: 'Ustadz Hasan' },
        },
      },
    }

    expect(resolveMyClassroomSupervisorName(supervisor)).toBe('Ustadz Hasan')
    expect(resolveMyClassroomSupervisorName(null)).toBeNull()
    expect(resolveMyClassroomSupervisorName(undefined)).toBeNull()
  })
})
