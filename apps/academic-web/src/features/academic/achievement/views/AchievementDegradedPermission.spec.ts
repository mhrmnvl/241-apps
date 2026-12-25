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
      username: 'student_affairs',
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

  it('says the list failed and loads it again on request', async () => {
    mocks.semestersList.mockResolvedValue([
      {
        id: 's1',
        isActive: true,
        type: { name: 'Ganjil' },
        academicYear: { id: 'y1', name: '2025/2026' },
      },
    ])
    mocks.achievementsList.mockRejectedValueOnce(new Error('offline'))
    const pinia = createPinia()
    setActivePinia(pinia)
    useAuthStore().setUser({
      id: 'u-staff',
      username: 'student_affairs',
      isActive: true,
      name: 'Staf Kesiswaan',
      roles: [],
      permissions: ['achievements.read', 'semesters.read'],
    })
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(AchievementView, {
      global: { plugins: [pinia, [VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    const alert = wrapper.get('[role="alert"]')
    expect(alert.text()).toContain('belum bisa dimuat')
    await alert.get('button').trigger('click')
    await flushPromises()

    expect(mocks.achievementsList).toHaveBeenCalledTimes(2)
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
  })
})
