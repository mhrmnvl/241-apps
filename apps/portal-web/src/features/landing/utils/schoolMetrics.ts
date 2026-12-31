import { sectionHref } from '../data/landingSections'
import type {
  SchoolAcademicSnapshot,
  SchoolEmployeeSnapshot,
  SchoolStudentSnapshot,
} from '../types'

interface SchoolFigures {
  student?: SchoolStudentSnapshot | null
  employee?: SchoolEmployeeSnapshot | null
  academic?: SchoolAcademicSnapshot | null
}

export interface SchoolMetric {
  id: string
  value: number
  label: string
  detail: string
  target: string
}

export function schoolMetrics({
  student,
  employee,
  academic,
}: SchoolFigures): SchoolMetric[] {
  const list: SchoolMetric[] = []

  if (student) {
    list.push({
      id: 'students',
      value: student.activeStudentCount,
      label: 'Siswa aktif',
      detail:
        student.graduatedStudentCount > 0
          ? `${student.graduatedStudentCount} alumni tercatat`
          : 'Terdaftar aktif di SIAKAD',
      target: sectionHref('profil'),
    })
  }

  if (employee) {
    list.push({
      id: 'teachers',
      value: employee.teacherCount,
      label: 'Guru pendidik',
      detail: `${employee.totalEmployees} total pegawai aktif`,
      target: sectionHref(employee.leadership?.length ? 'guru' : 'profil'),
    })
  }

  if (academic) {
    list.push({
      id: 'classrooms',
      value: academic.classroomCount,
      label: 'Rombel aktif',
      detail: academic.academicYear?.name
        ? `Tahun Ajaran ${academic.academicYear.name}`
        : 'Rombongan belajar berjalan',
      target:
        academic.grades.length || academic.extracurriculars.length
          ? sectionHref('kurikulum')
          : '/students',
    })
    list.push({
      id: 'subjects',
      value: academic.subjectCount,
      label: 'Mata pelajaran',
      detail: academic.primaryCurriculumName ?? 'Struktur kurikulum aktif',
      target:
        academic.grades.length || academic.extracurriculars.length
          ? sectionHref('kurikulum')
          : '/students',
    })
    list.push({
      id: 'extracurriculars',
      value: academic.extracurriculars.length,
      label: 'Ekstrakurikuler',
      detail: 'Pembinaan minat dan bakat',
      target: sectionHref('ekskul'),
    })
  }

  return list.filter((item) => item.value > 0)
}
