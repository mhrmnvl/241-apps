import { describe, expect, it } from 'vitest'
import { menuSections } from '@/config/menuConfig'
import { academicCalendarTypeRoutes } from '../academic-calendar-type/routes'
import { semesterTypeRoutes } from '../semester-type/routes'
import { OCCUPATIONS, REFERENCE_LISTS } from './lists'
import { referenceListRoutes } from './routes'

describe('reference lists and reference routes in academic-web', () => {
  it('manages the seventeen reference lists owned by academic-service', () => {
    expect(REFERENCE_LISTS).toHaveLength(17)
    expect(new Set(REFERENCE_LISTS.map((list) => list.path)).size).toBe(17)
    expect(OCCUPATIONS).toBe(REFERENCE_LISTS[0])
    expect(OCCUPATIONS.path).toBe('occupations')
  })

  it('routes every reference list behind /setting/:path and :path.read permission', () => {
    expect(referenceListRoutes).toHaveLength(17)
    for (const list of REFERENCE_LISTS) {
      const route = referenceListRoutes.find(
        (entry) => entry.meta?.referenceList === list.path,
      )
      expect(route?.path, list.path).toBe(`/setting/${list.path}`)
      expect(route?.meta?.requiresAuth).toBe(true)
      expect(route?.meta?.requiredPermission).toBe(`${list.path}.read`)
      expect(route?.meta?.title).toBe(list.singular)
    }
  })

  it('gates semester-type and academic-calendar-type on academic-calendar-types.read', () => {
    const semesterRoute = semesterTypeRoutes.find(
      (entry) => entry.path === '/setting/semester-type',
    )
    expect(semesterRoute?.meta?.requiresAuth).toBe(true)
    expect(semesterRoute?.meta?.requiredPermission).toBe(
      'academic-calendar-types.read',
    )

    const calendarTypeRoute = academicCalendarTypeRoutes.find(
      (entry) => entry.path === '/setting/academic-calendar-type',
    )
    expect(calendarTypeRoute?.meta?.requiresAuth).toBe(true)
    expect(calendarTypeRoute?.meta?.requiredPermission).toBe(
      'academic-calendar-types.read',
    )
  })

  it('registers all 17 reference lists and semester/calendar types in Pengaturan menu', () => {
    const settingsSection = menuSections.find(
      (section) => section.key === 'settings',
    )
    expect(settingsSection?.label).toBe('Pengaturan')
    expect(settingsSection?.requiredPermission).toBeUndefined()

    const refGroup = settingsSection?.items.find(
      (item) => item.key === 'settings-reference-lists',
    )
    expect(refGroup?.title).toBe('Data Referensi Santri')
    expect(refGroup?.items).toHaveLength(17)

    for (const list of REFERENCE_LISTS) {
      const entry = refGroup?.items?.find(
        (item) => item.url === `/setting/${list.path}`,
      )
      expect(entry?.requiredPermission, list.path).toBe(`${list.path}.read`)
      expect(entry?.title, list.path).toBe(list.menuLabel)
    }

    const academicRefGroup = settingsSection?.items.find(
      (item) => item.key === 'settings-academic-ref',
    )
    expect(academicRefGroup?.title).toBe('Data Akademik')
    const semesterMenu = academicRefGroup?.items?.find(
      (item) => item.url === '/setting/semester-type',
    )
    expect(semesterMenu?.title).toBe('Tipe Semester')
    expect(semesterMenu?.requiredPermission).toBe(
      'academic-calendar-types.read',
    )

    const calendarMenu = academicRefGroup?.items?.find(
      (item) => item.url === '/setting/academic-calendar-type',
    )
    expect(calendarMenu?.title).toBe('Tipe Kalender')
    expect(calendarMenu?.requiredPermission).toBe(
      'academic-calendar-types.read',
    )
  })
})
