import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import type {
  EmployeeLookupItem,
  DirectoryEmployeePayload,
  DirectoryEmployeesTablePayload,
  DirectoryStudentPayload,
  StudentLookupItem,
} from '../types'
import {
  buildEmployeeTableHtml,
  type EmployeeTableRow,
} from './sanitizeLetterHtml'

export function formatStudentGender(raw?: string | null): string {
  if (!raw) return '-'
  const normalized = raw.trim().toUpperCase()
  if (
    normalized === 'L' ||
    normalized === 'MALE' ||
    normalized === 'LAKI_LAKI'
  ) {
    return 'Laki-laki'
  }
  if (
    normalized === 'P' ||
    normalized === 'FEMALE' ||
    normalized === 'PEREMPUAN'
  ) {
    return 'Perempuan'
  }
  return raw
}

export function formatStudentBirthInfo(
  birthPlace?: string | null,
  birthDate?: string | null,
): string {
  const formattedDate = birthDate ? formatDate(birthDate, 'long') : ''
  if (birthPlace && formattedDate) return `${birthPlace}, ${formattedDate}`
  if (birthPlace) return birthPlace
  if (formattedDate) return formattedDate
  return '-'
}

export function buildStudentPayload(
  student: StudentLookupItem,
): DirectoryStudentPayload {
  const classroom = student.classroomName ?? '-'
  return {
    entityId: student.id,
    entityType: 'STUDENT',
    summary: `${student.name} (${classroom})`,
    placeholders: {
      nama_siswa: student.name,
      nis: student.nis || '-',
      nisn: student.nisn || '-',
      kelas: classroom,
      kelas_siswa: classroom,
      ttl_siswa: formatStudentBirthInfo(student.birthPlace, student.birthDate),
      jenis_kelamin_siswa: formatStudentGender(student.gender),
    },
  }
}

export function buildEmployeePayload(
  employee: EmployeeLookupItem,
): DirectoryEmployeePayload {
  const position = employee.positions.join(', ') || '-'
  return {
    entityId: employee.id,
    entityType: 'EMPLOYEE',
    summary: employee.name,
    placeholders: {
      nama_pegawai: employee.name,
      nip: employee.nip ?? '-',
      nip_pegawai: employee.nip ?? '-',
      jabatan_pegawai: position,
    },
  }
}

export function buildEmployeesTablePayload(
  entries: readonly { item: EmployeeLookupItem; role: string }[],
): DirectoryEmployeesTablePayload {
  const rows: EmployeeTableRow[] = entries.map((entry) => ({
    name: entry.item.name,
    position: entry.item.positions.join(', ') || '-',
    role: entry.role.trim() || undefined,
  }))
  return {
    rows,
    tableHtml: buildEmployeeTableHtml(rows),
    summary: `${rows.length} Pegawai`,
  }
}
