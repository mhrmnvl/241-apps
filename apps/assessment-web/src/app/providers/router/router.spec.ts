// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { menuSections } from '@/config/menuConfig'
import { assessmentRouteGuard } from './index'
import { routes } from './routes'

const EXPECTED_DOMAIN_ROUTES: {
  path: string
  name: string
  permission?: string
  extra?: Record<string, string>
}[] = [
  { path: '/dashboard', name: 'dashboard' },
  {
    path: '/assessment/tasks',
    name: 'AssessmentItems',
    permission: 'assessment-items.read',
    extra: { category: 'CLASSWORK' },
  },
  {
    path: '/assessment/items',
    name: 'AssessmentGrading',
    permission: 'student-scores.read',
    extra: { category: 'CLASSWORK' },
  },
  {
    path: '/assessment/weights',
    name: 'AssessmentWeights',
    permission: 'assessment-items.read',
  },
  {
    path: '/my/scores',
    name: 'my-scores',
    permission: 'student-scores.read-own',
  },
  {
    path: '/assessment/items/:assessmentItemId/grade',
    name: 'student-score-grading',
    permission: 'student-scores.read',
  },
  {
    path: '/my/attendance',
    name: 'my-attendance',
    permission: 'attendances.read-own',
  },
  { path: '/attendance', name: 'attendance' },
  {
    path: '/attendance/input',
    name: 'attendance-input',
    permission: 'attendances.manage',
  },
  {
    path: '/attendance/recap',
    name: 'attendance-recap',
    permission: 'attendances.read',
  },
  {
    path: '/cocurricular',
    name: 'cocurricular',
    permission: 'cocurricular-scores.read',
  },
  {
    path: '/extracurricular/scores',
    name: 'extracurricular-scores',
    permission: 'extracurricular-scores.read',
  },
  {
    path: '/report-card/final-scores',
    name: 'final-scores',
    permission: 'student-scores.read',
  },
  {
    path: '/class-teacher/ledger',
    name: 'homeroom-ledger',
    permission: 'homeroom-records.read',
  },
  {
    path: '/class-teacher/report-data',
    name: 'homeroom-report-card-data',
    permission: 'homeroom-records.read',
  },
  {
    path: '/settings/report-card',
    name: 'report-card-format-settings',
    permission: 'report-cards.update',
  },
  {
    path: '/my/absence',
    name: 'my-absence',
    permission: 'student-scores.read-own',
    extra: { learningSection: 'absence' },
  },
  {
    path: '/my/conduct',
    name: 'my-conduct',
    permission: 'student-scores.read-own',
    extra: { learningSection: 'conduct' },
  },
  {
    path: '/my/extracurricular',
    name: 'my-extracurricular',
    permission: 'student-scores.read-own',
    extra: { learningSection: 'extracurricular' },
  },
  {
    path: '/my/cocurricular',
    name: 'my-cocurricular',
    permission: 'student-scores.read-own',
    extra: { learningSection: 'cocurricular' },
  },
  {
    path: '/my/achievements',
    name: 'my-achievements',
    permission: 'student-scores.read-own',
    extra: { learningSection: 'achievements' },
  },
  {
    path: '/my/report-card',
    name: 'my-report-card',
    permission: 'report-cards.read-own',
  },
  {
    path: '/report-card',
    name: 'report-card',
    permission: 'report-cards.read',
  },
  {
    path: '/report-card/print',
    name: 'report-card-print',
    permission: 'homeroom-records.read',
  },
  {
    path: '/settings/rdm',
    name: 'rdm-settings',
    permission: 'assessment-settings.read',
  },
  {
    path: '/assessment/score-exchange',
    name: 'classwork-export',
    permission: 'assessment-items.rdm',
    extra: { exportKind: 'summative' },
  },
  {
    path: '/exam-score/export',
    name: 'exam-export',
    permission: 'assessment-items.rdm',
    extra: { exportKind: 'sas' },
  },
  {
    path: '/assessment/rdm-push',
    name: 'rdm-push-all',
    permission: 'assessment-items.rdm-push-all',
  },
  {
    path: '/assessment/persis-report',
    name: 'persis-report',
    permission: 'persis-reports.manage',
  },
  {
    path: '/settings/persis-report',
    name: 'persis-report-settings',
    permission: 'persis-reports.manage',
  },
  {
    path: '/exam-score',
    name: 'ExamScores',
    permission: 'exam-scores.read',
  },
]

describe('assessment-web router & 31-route permission matrix', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    setActivePinia(createPinia())
  })

  it('registers all 31 domain routes, root redirect, not-found, and matches every menuConfig URL', () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes,
    })

    expect(router.resolve('/').redirectedFrom?.fullPath ?? '/').toBe('/')
    expect(router.resolve('/tidak-ada').name).toBe('not-found')

    const allRoutes = router.getRoutes()
    for (const expected of EXPECTED_DOMAIN_ROUTES) {
      const match = allRoutes.find((r) => r.name === expected.name)
      expect(match, `Missing route ${expected.name}`).toBeDefined()
      expect(match?.path).toBe(expected.path)
      if (expected.permission) {
        expect(match?.meta.requiresAuth).toBe(true)
        expect(match?.meta.requiredPermission).toBe(expected.permission)
      }
      for (const [k, v] of Object.entries(expected.extra ?? {})) {
        expect(match?.meta[k]).toBe(v)
      }
    }

    const menuUrls = menuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items ? item.items.map((sub) => sub.url) : [item.url],
      ),
    )
    for (const url of menuUrls) {
      const resolved = router.resolve(url)
      expect(resolved.name, `Menu URL ${url} unresolved`).not.toBe('not-found')
    }
  })

  it('enforces authentication and permission guards cleanly', () => {
    const store = useAuthStore()

    expect(
      assessmentRouteGuard({
        path: '/report-card',
        meta: { requiresAuth: true, requiredPermission: 'report-cards.read' },
      }),
    ).toMatchObject({ name: 'login' })

    store.setUser({
      id: 'u-1',
      username: 'guru',
      isActive: true,
      roles: [],
      permissions: ['student-scores.read'],
    })

    expect(
      assessmentRouteGuard({
        path: '/report-card',
        meta: { requiresAuth: true, requiredPermission: 'report-cards.read' },
      }),
    ).toEqual({ name: 'dashboard' })

    expect(
      assessmentRouteGuard({
        path: '/report-card/final-scores',
        meta: { requiresAuth: true, requiredPermission: 'student-scores.read' },
      }),
    ).toBe(true)
  })
})
