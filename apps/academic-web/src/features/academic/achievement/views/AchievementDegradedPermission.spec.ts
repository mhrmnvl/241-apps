// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'

const mocks = vi.hoisted(() => ({
  semestersList: vi.fn().mockResolvedValue([]),
  classroomsList: vi.fn().mockResolvedValue([]),
  enrollmentsList: vi.fn().mockResolvedValue([]),
  achievementsList: vi.fn().mockResolvedValue([]),
  fieldsList: vi.fn().mockResolvedValue([]),
  levelsList: vi.fn().mockResolvedValue([]),
}))

vi.mock('@/features/academic/semester', () => ({
  semesterApi: { list: mocks.semestersList },
}))

vi.mock('@/features/academic/classroom', () => ({
  classroomApi: { list: mocks.classroomsList },
  studentEnrollmentApi: { list: mocks.enrollmentsList },
}))

vi.mock('../api/achievementApi', () => ({
  achievementApi: {
    list: mocks.achievementsList,
    fields: mocks.fieldsList,
    levels: mocks.levelsList,
    remove: vi.fn(),
  },
}))

import AchievementView from './AchievementView.vue'

afterEach(() => {
  vi.clearAllMocks()
})

describe('AchievementView degraded permission handling', () => {
  it('makes zero calls to /semesters, /competition-fields, or /competition-levels and shows fallback notice when those permissions are absent', async () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    const auth = useAuthStore()
    auth.setUser({
      id: 'u-staff',
      identifier: 'student_affairs',
      isActive: true,
      name: 'Staf Kesiswaan',
      roles: [],
      permissions: ['achievements.read', 'classrooms.read', 'enrollments.read'],
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const wrapper = mount(AchievementView, {
      global: {
        plugins: [pinia, [VueQueryPlugin, { queryClient }]],
      },
    })
    await flushPromises()

    expect(mocks.semestersList).not.toHaveBeenCalled()
    expect(mocks.fieldsList).not.toHaveBeenCalled()
    expect(mocks.levelsList).not.toHaveBeenCalled()
    expect(mocks.achievementsList).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('semester')
  })
})
