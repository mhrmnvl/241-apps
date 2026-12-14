// @vitest-environment happy-dom
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  authSessionService,
  useAuthStore,
} from '@mts241alikhlash/platform/auth'
import { REFERENCE_LISTS } from '@/features/academic/reference-list/lists'
import router, { academicRouteGuard, landingPath } from './router'

describe('academic router landingPath and guards', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue(null)
  })

  it('registers root redirect, profile routes, auth routes, and not-found route', () => {
    const rootResolved = router.resolve('/')
    expect(
      rootResolved.matched.some(
        (record) => record.redirect === '/academic/info',
      ),
    ).toBe(true)
    expect(router.resolve('/profile').name).toBe('profile-view')
    expect(router.resolve('/profile/edit').name).toBe('profile-edit')
    expect(router.resolve('/profile/STUDENT/user-1').name).toBe(
      'profile-other-view',
    )
    expect(router.resolve({ name: 'login' }).name).toBe('login')
    expect(router.resolve('/definitely-unknown-route').name).toBe('not-found')
  })

  it('registers academic info and academic setting routes with exact permissions', () => {
    const info = router.resolve('/academic/info')
    expect(info.name).toBe('academic-info')
    expect(info.meta.requiredPermission).toBe('academic-calendars.read')

    for (const [path, name] of [
      ['/setting/weekly-holiday', 'weekly-holiday'],
      ['/setting/passing-score', 'passing-score'],
      ['/setting/school-identity', 'school-identity'],
    ] as const) {
      const resolved = router.resolve(path)
      expect(resolved.name, path).toBe(name)
      expect(resolved.meta.requiredPermission, path).toBe(
        'academic-settings.read',
      )
    }
  })

  it('registers academic year, semester, and promotion routes with exact permissions', () => {
    const academicYear = router.resolve('/academic/academic-year')
    expect(academicYear.name).toBe('academic-year')
    expect(academicYear.meta.requiredPermission).toBe('academic-years.update')

    const semester = router.resolve('/academic/semester')
    expect(semester.name).toBe('semester')
    expect(semester.meta.requiredPermission).toBe('semesters.update')

    const promotion = router.resolve('/academic/semester/promotion')
    expect(promotion.name).toBe('promotion')
    expect(promotion.meta.requiredPermission).toBe('semesters.create')
  })

  it('registers all 4 education calendar routes with exact permissions', () => {
    const calendar = router.resolve('/academic/education-calendar')
    expect(calendar.name).toBe('academic-calendar')
    expect(calendar.meta.requiredPermission).toBe('academic-calendars.read')

    const manage = router.resolve('/academic/education-calendar/manage')
    expect(manage.name).toBe('academic-calendar-manage')
    expect(manage.meta.requiredPermission).toBe('academic-calendars.create')

    const create = router.resolve('/academic/education-calendar/manage/create')
    expect(create.name).toBe('academic-calendar-create')
    expect(create.meta.requiredPermission).toBe('academic-calendars.create')

    const edit = router.resolve(
      '/academic/education-calendar/manage/cal-1/edit',
    )
    expect(edit.name).toBe('academic-calendar-edit')
    expect(edit.meta.requiredPermission).toBe('academic-calendars.update')
  })

  it('registers grade, curriculum, and curriculum subject routes with exact permissions', () => {
    const grade = router.resolve('/academic/grade')
    expect(grade.name).toBe('grade')
    expect(grade.meta.requiredPermission).toBe('classrooms.update')

    const curriculum = router.resolve('/academic/curriculum')
    expect(curriculum.name).toBe('curricula')
    expect(curriculum.meta.requiredPermission).toBe('curricula.read')

    const curriculumSubject = router.resolve(
      '/academic/curriculum/cur-1/subject',
    )
    expect(curriculumSubject.name).toBe('curriculum-subject')
    expect(curriculumSubject.meta.requiredPermission).toBe(
      'curriculum-subjects.read',
    )
  })

  it('registers subject, subject-order, my-subject, and time-slot routes with exact permissions', () => {
    const subject = router.resolve('/learning/subject')
    expect(subject.name).toBe('subject')
    expect(subject.meta.requiredPermission).toBe('subjects.read')

    const mySubject = router.resolve('/learning/my-subject')
    expect(mySubject.name).toBe('my-subject')
    expect(mySubject.meta.requiredPermission).toBe('classrooms.read-own')

    const subjectOrder = router.resolve('/learning/subject-order')
    expect(subjectOrder.name).toBe('subject-order')
    expect(subjectOrder.meta.requiredPermission).toBe('subjects.read')

    const timeSlot = router.resolve('/learning/time-slot')
    expect(timeSlot.name).toBe('time-slot')
    expect(timeSlot.meta.requiredPermission).toBe('time-slots.update')

    const timeSlotType = router.resolve('/setting/time-slot-type')
    expect(timeSlotType.name).toBe('time-slot-type')
    expect(timeSlotType.meta.requiredPermission).toBe('time-slots.read')
  })

  it('registers classroom, classroom-manage, and my-classroom routes with exact permissions', () => {
    const classroom = router.resolve('/academic/classroom')
    expect(classroom.name).toBe('classroom')
    expect(classroom.meta.requiredPermission).toBe('classrooms.read')

    const manage = router.resolve('/academic/classroom/cls-1/manage')
    expect(manage.name).toBe('classroom-manage')
    expect(manage.meta.requiredPermission).toBe('classrooms.read')

    const myClassroom = router.resolve('/academic/my/classroom')
    expect(myClassroom.name).toBe('my-classroom')
    expect(myClassroom.meta.requiredPermission).toBe('classrooms.read-own')
  })

  it('registers teaching-assignment, lesson, and schedule routes with exact permissions', () => {
    const ta = router.resolve('/learning/teaching-assignment')
    expect(ta.name).toBe('teaching-assignment')
    expect(ta.meta.requiredAnyPermission).toEqual([
      'teaching-assignments.read',
      'teaching-assignments.read-own',
    ])

    const lesson = router.resolve('/learning/lesson')
    expect(lesson.name).toBe('lesson')
    expect(lesson.meta.requiredPermission).toBe('schedules.read')

    const editor = router.resolve('/learning/lesson/cls-1')
    expect(editor.name).toBe('classroom-schedule-editor')
    expect(editor.meta.requiredPermission).toBe('schedules.read')

    const mySchedule = router.resolve('/academic/my/schedule')
    expect(mySchedule.name).toBe('my-schedule')
    expect(mySchedule.meta.requiredPermission).toBe('schedules.read-own')

    const scheduleView = router.resolve('/schedule')
    expect(scheduleView.name).toBe('schedule-view')
    expect(scheduleView.meta.requiredPermission).toBe('schedules.read')
  })

  it('registers student, parent, and student-parent routes with exact permissions', () => {
    const students = router.resolve('/student')
    expect(students.name).toBe('students')
    expect(students.meta.requiredPermission).toBe('students.read')

    const studentCreate = router.resolve('/student/create')
    expect(studentCreate.name).toBe('student-create')
    expect(studentCreate.meta.requiredPermission).toBe('students.create')

    const studentAccounts = router.resolve('/student/account')
    expect(studentAccounts.name).toBe('student-accounts')
    expect(studentAccounts.meta.requiredPermission).toBe('students.read')

    const parent = router.resolve('/data/parent')
    expect(parent.name).toBe('parent')
    expect(parent.meta.requiredPermission).toBe('parents.read')

    const parentRelation = router.resolve('/data/parent-relation')
    expect(parentRelation.name).toBe('student-parent')
    expect(parentRelation.meta.requiredPermission).toBe('students.update')
  })

  it('registers graduation, alumni, extracurricular, and achievement routes completing the full 55-route matrix', () => {
    const graduation = router.resolve('/academic/graduation')
    expect(graduation.name).toBe('graduation')
    expect(graduation.meta.requiredPermission).toBe('graduations.read')

    const alumni = router.resolve('/student/alumni')
    expect(alumni.name).toBe('student-graduation')
    expect(alumni.meta.requiredPermission).toBe('graduations.read')

    const extracurricular = router.resolve('/student/extracurricular')
    expect(extracurricular.name).toBe('extracurriculars')
    expect(extracurricular.meta.requiredPermission).toBe(
      'extracurriculars.read',
    )

    const achievement = router.resolve('/student/achievement')
    expect(achievement.name).toBe('achievements')
    expect(achievement.meta.requiredPermission).toBe('achievements.read')

    const allPaths = [
      '/academic/info',
      '/setting/weekly-holiday',
      '/setting/passing-score',
      '/setting/school-identity',
      '/setting/academic-calendar-type',
      '/setting/semester-type',
      ...REFERENCE_LISTS.map((list) => `/setting/${list.path}`),
      '/academic/academic-year',
      '/academic/semester',
      '/academic/semester/promotion',
      '/academic/education-calendar',
      '/academic/education-calendar/manage',
      '/academic/education-calendar/manage/create',
      '/academic/education-calendar/manage/cal-1/edit',
      '/academic/grade',
      '/academic/curriculum',
      '/academic/curriculum/cur-1/subject',
      '/learning/subject',
      '/learning/my-subject',
      '/learning/subject-order',
      '/learning/time-slot',
      '/setting/time-slot-type',
      '/academic/classroom',
      '/academic/classroom/cls-1/manage',
      '/academic/my/classroom',
      '/learning/teaching-assignment',
      '/learning/lesson',
      '/learning/lesson/cls-1',
      '/academic/my/schedule',
      '/schedule',
      '/student',
      '/student/create',
      '/student/account',
      '/data/parent',
      '/data/parent-relation',
      '/academic/graduation',
      '/student/alumni',
      '/student/extracurricular',
      '/student/achievement',
    ]

    expect(allPaths).toHaveLength(55)
    for (const path of allPaths) {
      expect(router.resolve(path).name, `route ${path}`).not.toBe('not-found')
    }
  })

  it('registers all 19 reference routes with exact permissions', () => {
    const calendarType = router.resolve('/setting/academic-calendar-type')
    expect(calendarType.name).toBe('AcademicCalendarTypeList')
    expect(calendarType.meta.requiredPermission).toBe(
      'academic-calendar-types.read',
    )

    const semesterType = router.resolve('/setting/semester-type')
    expect(semesterType.name).toBe('SemesterTypeList')
    expect(semesterType.meta.requiredPermission).toBe(
      'academic-calendar-types.read',
    )

    for (const list of REFERENCE_LISTS) {
      const resolved = router.resolve(`/setting/${list.path}`)
      expect(resolved.name, list.path).toBe(`ReferenceList:${list.path}`)
      expect(resolved.meta.requiredPermission, list.path).toBe(
        `${list.path}.read`,
      )
    }
  })

  it('computes landingPath across all permission profiles without infinite redirects', () => {
    expect(landingPath(['academic-calendars.read'])).toBe('/academic/info')
    expect(landingPath(['students.read'])).toBe('/student')
    expect(landingPath(['classrooms.read'])).toBe('/academic/classroom')
    expect(landingPath(['extracurriculars.read'])).toBe(
      '/student/extracurricular',
    )
    expect(landingPath(['achievements.read'])).toBe('/student/achievement')
    expect(landingPath(['schedules.read-own'])).toBe('/academic/my/schedule')
    expect(landingPath(['classrooms.read-own'])).toBe('/academic/my/classroom')
    expect(landingPath([])).toBe('/profile')
    expect(landingPath(['unrelated.read'])).toBe('/profile')

    expect(landingPath(['students.read', 'academic-calendars.read'])).toBe(
      '/academic/info',
    )
    expect(landingPath(['extracurriculars.read', 'students.read'])).toBe(
      '/student',
    )
  })

  it('redirects unauthenticated protected navigation to login', () => {
    expect(academicRouteGuard(router.resolve('/profile'))).toEqual({
      name: 'login',
    })
  })

  it('hydrates user from authSessionService when store is empty', () => {
    vi.spyOn(authSessionService, 'hydrateUser').mockReturnValue({
      id: 'user-1',
      identifier: 'staff1',
      isActive: true,
      name: 'Staf Akademik',
      roles: [],
      permissions: ['academic-calendars.read'],
    })

    expect(
      academicRouteGuard({
        path: '/academic/info',
        meta: {
          requiresAuth: true,
          requiredPermission: 'academic-calendars.read',
        },
      }),
    ).toBe(true)
  })

  it('redirects authenticated guestOnly navigation to landingPath', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-1',
      identifier: 'student-staff',
      isActive: true,
      name: 'Staf Kesiswaan',
      roles: [],
      permissions: ['students.read'],
    })
    expect(academicRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/student',
    })

    store.setUser({
      id: 'user-2',
      identifier: 'ekskul-coord',
      isActive: true,
      name: 'Koordinator Ekskul',
      roles: [],
      permissions: ['extracurriculars.read'],
    })
    expect(academicRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/student/extracurricular',
    })

    store.setUser({
      id: 'user-3',
      identifier: 'empty-user',
      isActive: true,
      name: 'Pengguna Baru',
      roles: [],
      permissions: [],
    })
    expect(academicRouteGuard(router.resolve({ name: 'login' }))).toEqual({
      path: '/profile',
    })
  })

  it('enforces requiredPermission and requiredAnyPermission without redirect loops', () => {
    const store = useAuthStore()
    store.setUser({
      id: 'user-4',
      identifier: 'student-only',
      isActive: true,
      name: 'Staf Kesiswaan',
      roles: [],
      permissions: ['students.read'],
    })

    expect(
      academicRouteGuard({
        path: '/academic/info',
        meta: {
          requiresAuth: true,
          requiredPermission: 'academic-calendars.read',
        },
      }),
    ).toEqual({ path: '/student' })

    expect(
      academicRouteGuard({
        path: '/student',
        meta: {
          requiresAuth: true,
          requiredPermission: 'academic-years.update',
        },
      }),
    ).toEqual({ path: '/profile' })

    expect(
      academicRouteGuard({
        path: '/learning/teaching-assignment',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: [
            'teaching-assignments.read',
            'teaching-assignments.read-own',
          ],
        },
      }),
    ).toEqual({ path: '/student' })

    store.setUser({
      id: 'user-5',
      identifier: 'teacher',
      isActive: true,
      name: 'Guru Mapel',
      roles: [],
      permissions: ['teaching-assignments.read-own'],
    })
    expect(
      academicRouteGuard({
        path: '/learning/teaching-assignment',
        meta: {
          requiresAuth: true,
          requiredAnyPermission: [
            'teaching-assignments.read',
            'teaching-assignments.read-own',
          ],
        },
      }),
    ).toBe(true)

    store.setUser({
      id: 'user-6',
      identifier: 'zero-perms',
      isActive: true,
      name: 'Tanpa Izin',
      roles: [],
      permissions: [],
    })
    expect(
      academicRouteGuard({
        path: '/academic/info',
        meta: {
          requiresAuth: true,
          requiredPermission: 'academic-calendars.read',
        },
      }),
    ).toEqual({ path: '/profile' })
  })
})
