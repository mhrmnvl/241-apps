import type { components as AcademicSchemas } from '@mts241alikhlash/academic-api'
import type { components as HrSchemas } from '@mts241alikhlash/hr-api'
import type { components as StudentSchemas } from '@mts241alikhlash/student-api'
import {
  academicClient,
  hrClient,
  studentClient,
  unwrapPage,
} from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  AcademicYearOption,
  CalendarEntry,
  CalendarTypeOption,
  PersonOption,
} from '../types'

type EmployeeOption = HrSchemas['schemas']['EmployeeOptionDto']
type StudentOption = StudentSchemas['schemas']['StudentOptionDto']
type AcademicYearDto = AcademicSchemas['schemas']['AcademicYearDto']
type CalendarTypeDto = AcademicSchemas['schemas']['CalendarTypeDto']
type AcademicCalendarDto = AcademicSchemas['schemas']['AcademicCalendarDto']

export const lookupApi = {
  async listEmployees(): Promise<PersonOption[]> {
    const rows = await fetchAllPages<EmployeeOption>((page, limit) =>
      unwrapPage<EmployeeOption>(
        hrClient.GET('/employees/options', {
          params: { query: { isActive: true, page, limit } },
        }),
      ),
    )
    return rows
      .filter((emp) => Boolean(emp.username))
      .map((emp) => ({
        userId: emp.userId,
        name: emp.name ?? emp.username ?? 'Tanpa nama',
        username: emp.nip ?? emp.username ?? '-',
      }))
  },

  async listStudents(): Promise<PersonOption[]> {
    const rows = await fetchAllPages<StudentOption>((page, limit) =>
      unwrapPage<StudentOption>(
        studentClient.GET('/students/options', {
          params: { query: { isActive: true, page, limit } },
        }),
      ),
    )
    return rows.map((student) => ({
      userId: student.userId,
      name: student.name ?? student.username,
      username: student.username,
    }))
  },

  async listAcademicYears(): Promise<AcademicYearOption[]> {
    const rows = await fetchAllPages<AcademicYearDto>((page, limit) =>
      unwrapPage<AcademicYearDto>(
        academicClient.GET('/academic-years', {
          params: { query: { page, limit } },
        }),
      ),
    )
    return rows.map((y) => ({ id: y.id, name: y.name, isActive: y.isActive }))
  },

  async listCalendarTypes(): Promise<CalendarTypeOption[]> {
    const rows = await fetchAllPages<CalendarTypeDto>((page, limit) =>
      unwrapPage<CalendarTypeDto>(
        academicClient.GET('/academic-calendar-types', {
          params: { query: { isActive: true, page, limit } },
        }),
      ),
    )
    return rows.map((t) => ({ id: t.id, name: t.name }))
  },

  async listCalendarEntries(
    academicYearId: string,
    typeId: string,
  ): Promise<CalendarEntry[]> {
    const rows = await fetchAllPages<AcademicCalendarDto>((page, limit) =>
      unwrapPage<AcademicCalendarDto>(
        academicClient.GET('/academic-calendars', {
          params: { query: { academicYearId, typeId, page, limit } },
        }),
      ),
    )
    return rows.map((entry) => ({
      id: entry.id,
      title: entry.title,
      startDate: entry.startDate,
      endDate: entry.endDate,
    }))
  },
}
