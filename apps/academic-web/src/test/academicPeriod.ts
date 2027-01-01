import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, vi } from 'vitest'
import { h } from 'vue'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { classroomRoutes } from '@/features/academic/classroom/routes'
import { lessonRoutes } from '@/features/academic/lesson/routes'
import { teachingAssignmentRoutes } from '@/features/academic/teaching-assignment/routes'

const api = vi.hoisted(() => ({ GET: vi.fn(), PUT: vi.fn(), POST: vi.fn() }))
export { api }
vi.mock('@/shared/api/clients', async (original) => ({
  ...(await original<object>()),
  academicClient: api,
  studentClient: api,
  employeeClient: api,
}))
const active = { id: 'active', name: '2026/2027', isActive: true }
const next = { id: 'next', name: '2027/2028', isActive: false }
const odd = { sequence: 1, name: 'Ganjil' }
const even = { sequence: 2, name: 'Genap' }
const terms = [
  { id: 'second', academicYear: next, type: even, startDate: '2099-12-01' },
  { id: 'future', academicYear: next, type: odd, startDate: '2099-07-01' },
  { id: 'now', academicYear: active, type: even, startDate: '2001-12-01' },
  { id: 'past', academicYear: active, type: odd, startDate: '2001-07-01' },
].map((s) => ({
  ...s,
  academicYearId: s.academicYear.id,
  isActive: s.id === 'now',
}))
function classroom(year = next) {
  return {
    id: year.id,
    academicYearId: year.id,
    academicYear: year,
    code: year.id,
    displayName: 'VII A',
    grade: { name: 'VII' },
    capacity: 30,
    isActive: true,
    classroomSupervisors: [],
  }
}
const permissions = [
  'classrooms.read',
  'classrooms.update',
  'enrollments.read',
  'enrollments.create',
  'enrollments.update',
  'enrollments.delete',
  'employees.read',
  'schedules.read',
  'schedules.update',
  'teaching-assignments.read',
  'teaching-assignments.create',
  'semesters.read',
  'semesters.create',
]
const cleanup: (() => void)[] = []
export async function open(
  path: string,
  without: string[] = [],
  missingYear = false,
) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'staff',
    username: 'staff',
    isActive: true,
    roles: [],
    permissions: permissions.filter((p) => !without.includes(p)),
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      ...lessonRoutes,
      ...teachingAssignmentRoutes,
      ...classroomRoutes,
      { path: '/:pathMatch(.*)*', component: RouterView },
    ],
  })
  if (missingYear)
    semesters = terms.filter((s) => s.academicYearId === 'active')
  await router.push(path)
  const wrapper = mount(
    { render: () => h(TooltipProvider, null, () => h(RouterView)) },
    { global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] } },
  )
  cleanup.push(() => {
    wrapper.unmount()
    queryClient.clear()
  })
  await flushPromises()
  return { wrapper, router }
}
const answer = (data: object) => ({
  response: new Response(),
  data: {
    data,
    meta: { total: Array.isArray(data) ? data.length : 0, page: 1, limit: 100 },
  },
})
let semesters = terms
beforeEach(() => {
  semesters = terms
  api.GET.mockImplementation(
    (
      url: string,
      options: {
        params?: { path?: { id: string }; query?: { academicYearId?: string } }
      },
    ) => {
      const params = options?.params
      switch (url) {
        case '/semesters':
          return answer(semesters)
        case '/classrooms':
          return answer([
            classroom(params?.query?.academicYearId === 'next' ? next : active),
          ])
        case '/classrooms/{id}':
          return answer(
            classroom(params?.path?.id === 'active' ? active : next),
          )
        case '/student-enrollments':
          return answer([
            {
              id: 'e',
              studentId: 'p',
              status: 'ACTIVE',
              student: { user: { profile: { name: 'Rina' } } },
            },
          ])
        case '/grades':
        case '/employees/options':
        case '/classroom-structures':
        case '/classroom-supervisors':
        case '/teaching-assignments':
        case '/schedules/by-classroom/{classroomId}':
          return answer([])
        default:
          throw new Error(`Unexpected GET ${url}`)
      }
    },
  )
  api.POST.mockResolvedValue(answer({ created: 1, skipped: [] }))
  api.PUT.mockResolvedValue(answer({ created: 0, day: 'MONDAY' }))
})
afterEach(() => {
  cleanup.splice(0).forEach((dispose) => dispose())
  vi.resetAllMocks()
})
export function query(url: string) {
  return api.GET.mock.calls.filter(([path]) => path === url).at(-1)?.[1]?.params
    ?.query
}
