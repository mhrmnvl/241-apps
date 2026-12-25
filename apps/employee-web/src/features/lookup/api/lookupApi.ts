import type { components as AcademicSchemas } from '@mts241alikhlash/academic-api'
import type { components as EmployeeSchemas } from '@mts241alikhlash/employee-api'
import type { components as StudentSchemas } from '@mts241alikhlash/student-api'
import {
  academicClient,
  employeeClient,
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

type EmployeeDto = EmployeeSchemas['schemas']['EmployeeDto']
type StudentDto = StudentSchemas['schemas']['StudentDto']
type AcademicYearDto = AcademicSchemas['schemas']['AcademicYearDto']
type CalendarTypeDto = AcademicSchemas['schemas']['CalendarTypeDto']
type AcademicCalendarDto = AcademicSchemas['schemas']['AcademicCalendarDto']

export const lookupApi = {
  async listEmployees(): Promise<PersonOption[]> {
    const rows = await fetchAllPages<EmployeeDto>((page, limit) =>
      unwrapPage<EmployeeDto>(
        employeeClient.GET('/employees', {
          params: { query: { isActive: true, page, limit } },
        }),
      ),
    )
    return rows
      .filter((emp) => Boolean(emp.user?.id))
      .map((emp) => ({
        userId: emp.user?.id ?? emp.userId,
        name: emp.user?.profile?.name ?? emp.user?.username ?? 'Tanpa nama',
        username: emp.nip ?? emp.user?.username ?? '-',
      }))
  },

  async listStudents(): Promise<PersonOption[]> {
    const rows = await fetchAllPages<StudentDto>((page, limit) =>
      unwrapPage<StudentDto>(
        studentClient.GET('/students', {
          params: { query: { isActive: true, page, limit } },
        }),
      ),
    )
    return rows.map((student) => ({
      userId: student.user.id,
      name: student.user.profile?.name ?? student.user.username,
      username: student.user.username,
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
