// @vitest-environment happy-dom
import { ref } from 'vue'
import { describe, expect, it } from 'vitest'
import { useMenuVisibility } from '@mts241alikhlash/web-shared/composables/useMenuVisibility'
import router from '@/app/providers/router'
import { menuSections } from './menuConfig'

describe('academic menuConfig', () => {
  it('omits section-level requiredPermission so child items control visibility', () => {
    expect(Array.isArray(menuSections)).toBe(true)
    for (const section of menuSections) {
      expect(section.requiredPermission).toBeUndefined()
      expect(section.requiredAnyPermission).toBeUndefined()
    }
  })

  it('uses plain Indonesian labels without menu.* i18n keys', () => {
    for (const section of menuSections) {
      expect(section.label).not.toMatch(/^menu\./)
      for (const item of section.items) {
        expect(item.title).not.toMatch(/^menu\./)
        for (const sub of item.items ?? []) {
          expect(sub.title).not.toMatch(/^menu\./)
        }
      }
    }
  })

  it('resolves every configured menu item URL to a registered route', () => {
    const urls = menuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items ? item.items.map((sub) => sub.url) : [item.url],
      ),
    )

    for (const url of urls) {
      expect(router.resolve(url).name, `missing route for ${url}`).not.toBe(
        'not-found',
      )
    }
  })

  it('aligns every menu item permission with its resolved route permission', () => {
    const entries = menuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        (item.items ?? [item]).map((entry) => ({
          url: entry.url,
          requiredPermission: entry.requiredPermission,
        })),
      ),
    )

    for (const entry of entries) {
      const resolved = router.resolve(entry.url)
      if (resolved.meta.requiredPermission) {
        expect(entry.requiredPermission, entry.url).toBe(
          resolved.meta.requiredPermission,
        )
      }
    }
  })

  it('shows Pengaturan section when user only holds academic-calendar-types.read', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref(['academic-calendar-types.read']),
    })
    expect(filteredSections.value).toHaveLength(1)
    expect(filteredSections.value[0]?.key).toBe('settings')
    expect(filteredSections.value[0]?.items).toHaveLength(1)
    expect(filteredSections.value[0]?.items[0]?.key).toBe(
      'settings-academic-ref',
    )
    expect(
      filteredSections.value[0]?.items[0]?.items?.map((item) => item.url),
    ).toEqual(['/setting/semester-type', '/setting/academic-calendar-type'])
  })

  it('shows academic settings menu items in Spec 8.1 order when user holds academic-settings.read', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref(['academic-settings.read']),
    })
    expect(filteredSections.value).toHaveLength(1)
    expect(
      filteredSections.value[0]?.items[0]?.items?.map((item) => ({
        title: item.title,
        url: item.url,
      })),
    ).toEqual([
      { title: 'Hari Libur Mingguan', url: '/setting/weekly-holiday' },
      { title: 'Identitas Madrasah', url: '/setting/school-identity' },
      { title: 'Nilai KKM', url: '/setting/passing-score' },
    ])
  })

  it('shows Akademik -> Periode Akademik items matching user permissions', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref([
        'academic-years.update',
        'semesters.update',
        'semesters.create',
      ]),
    })
    expect(filteredSections.value).toHaveLength(1)
    expect(filteredSections.value[0]?.key).toBe('academic')
    expect(filteredSections.value[0]?.label).toBe('Akademik')
    expect(filteredSections.value[0]?.items[0]?.title).toBe('Periode Akademik')
    expect(
      filteredSections.value[0]?.items[0]?.items?.map((item) => ({
        title: item.title,
        url: item.url,
        requiredPermission: item.requiredPermission,
      })),
    ).toEqual([
      {
        title: 'Tahun Ajaran',
        url: '/academic/academic-year',
        requiredPermission: 'academic-years.update',
      },
      {
        title: 'Semester',
        url: '/academic/semester',
        requiredPermission: 'semesters.update',
      },
      {
        title: 'Kenaikan Kelas',
        url: '/academic/semester/promotion',
        requiredPermission: 'semesters.create',
      },
    ])
  })

  it('shows Akademik -> Kalender Pendidikan items matching user permissions', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref([
        'academic-calendars.read',
        'academic-calendars.create',
      ]),
    })
    expect(filteredSections.value).toHaveLength(1)
    expect(filteredSections.value[0]?.key).toBe('academic')
    expect(filteredSections.value[0]?.items[0]?.title).toBe(
      'Kalender Pendidikan',
    )
    expect(
      filteredSections.value[0]?.items[0]?.items?.map((item) => ({
        title: item.title,
        url: item.url,
        requiredPermission: item.requiredPermission,
      })),
    ).toEqual([
      {
        title: 'Kalender',
        url: '/academic/education-calendar',
        requiredPermission: 'academic-calendars.read',
      },
      {
        title: 'Manajemen Kalender',
        url: '/academic/education-calendar/manage',
        requiredPermission: 'academic-calendars.create',
      },
    ])
  })

  it('shows Akademik -> Kelas and Pengajaran items for grade and curriculum', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref(['classrooms.update', 'curricula.read']),
    })
    expect(filteredSections.value).toHaveLength(1)
    expect(filteredSections.value[0]?.key).toBe('academic')
    expect(
      filteredSections.value[0]?.items.map((group) => ({
        title: group.title,
        urls: group.items?.map((item) => item.url),
      })),
    ).toEqual([
      { title: 'Kelas', urls: ['/academic/grade'] },
      { title: 'Pengajaran', urls: ['/academic/curriculum'] },
    ])
  })

  it('shows subject, subject-order, time-slot, time-slot-type, and my-subject items per permission', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref([
        'subjects.read',
        'time-slots.read',
        'time-slots.update',
        'classrooms.read-own',
      ]),
    })
    expect(filteredSections.value.map((s) => s.key)).toEqual([
      'academic',
      'settings',
      'student-view',
    ])
    expect(
      filteredSections.value[0]?.items[0]?.items?.map((i) => i.url),
    ).toEqual([
      '/learning/subject',
      '/learning/subject-order',
      '/learning/time-slot',
    ])
    expect(
      filteredSections.value[1]?.items[0]?.items?.map((i) => i.url),
    ).toEqual(['/setting/time-slot-type'])
    expect(
      filteredSections.value[2]?.items[0]?.items?.map((i) => i.url),
    ).toEqual(['/academic/my/classroom', '/learning/my-subject'])
  })

  it('shows Daftar Kelas when user holds classrooms.read', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref(['classrooms.read']),
    })
    expect(filteredSections.value).toHaveLength(1)
    expect(
      filteredSections.value[0]?.items[0]?.items?.map((i) => i.url),
    ).toEqual(['/academic/classroom'])
  })

  it('shows teaching-assignment, lesson, and my-schedule items per permission', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref([
        'teaching-assignments.read-own',
        'schedules.read',
        'schedules.read-own',
      ]),
    })
    expect(filteredSections.value.map((s) => s.key)).toEqual([
      'academic',
      'student-view',
    ])
    expect(
      filteredSections.value[0]?.items[0]?.items?.map((i) => i.url),
    ).toEqual(['/learning/teaching-assignment', '/learning/lesson'])
    expect(
      filteredSections.value[1]?.items[0]?.items?.map((i) => i.url),
    ).toEqual(['/academic/my/schedule'])
  })

  it('shows Kesiswaan items for student, account, parent, and parent-relation permissions', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref(['students.read', 'parents.read', 'students.update']),
    })
    expect(filteredSections.value).toHaveLength(1)
    expect(filteredSections.value[0]?.key).toBe('student-affairs')
    expect(filteredSections.value[0]?.label).toBe('Kesiswaan')
    expect(
      filteredSections.value[0]?.items[0]?.items?.map((i) => i.url),
    ).toEqual([
      '/student',
      '/student/account',
      '/data/parent',
      '/data/parent-relation',
    ])
  })

  it('shows Kesiswaan extracurricular, achievement, and graduation items per permission', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref([
        'extracurriculars.read',
        'achievements.read',
        'graduations.read',
      ]),
    })
    expect(filteredSections.value).toHaveLength(1)
    expect(filteredSections.value[0]?.key).toBe('student-affairs')
    const urls = filteredSections.value[0]?.items.flatMap((item) =>
      item.items ? item.items.map((sub) => sub.url) : [item.url],
    )
    expect(urls).toEqual([
      '/student/extracurricular',
      '/student/achievement',
      '/academic/graduation',
      '/student/alumni',
    ])
  })

  it('hides all sections when user has zero permissions', () => {
    const { filteredSections } = useMenuVisibility(menuSections, {
      roles: ref([]),
      permissions: ref([]),
    })
    expect(filteredSections.value).toEqual([])
  })
})
