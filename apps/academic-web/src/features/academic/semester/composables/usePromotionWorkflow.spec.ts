// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { academicYearApi } from '@/features/academic/academic-year'
import { semesterApi } from '../api/semesterApi'
import { usePromotionWorkflow } from './usePromotionWorkflow'

describe('usePromotionWorkflow year cycle selection', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
  })

  it('clears the selected class after promotion and keeps the officer on the same page', async () => {
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'user-1',
      username: 'admin',
      isActive: true,
      name: 'Admin Akademik',
      roles: [],
      permissions: [
        'academic-years.read',
        'classrooms.read',
        'semesters.create',
      ],
    })

    vi.spyOn(academicYearApi, 'list').mockResolvedValue([
      { id: 'ay-2026', name: '2026/2027', startYear: 2026, isActive: true },
      { id: 'ay-2027', name: '2027/2028', startYear: 2027, isActive: false },
    ])
    const recommend = vi
      .spyOn(semesterApi, 'recommendPromotions')
      .mockResolvedValue({
        items: [],
        totalStudents: 0,
        excludedGraduatingCount: 0,
      })
    vi.spyOn(semesterApi, 'listClassroomsByAcademicYear').mockResolvedValue([])
    vi.spyOn(semesterApi, 'executePromotions').mockResolvedValue({
      promoted: 1,
      repeated: 0,
      skipped: 0,
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/academic/semester', component: { template: '<div />' } },
      ],
    })
    await router.push('/')

    const captured: { workflow?: ReturnType<typeof usePromotionWorkflow> } = {}
    const Host = defineComponent({
      setup() {
        captured.workflow = usePromotionWorkflow()
        return () => h('div')
      },
    })

    mount(Host, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient }]],
      },
    })

    await flushPromises()
    await nextTick()

    expect(captured.workflow?.selectedSourceYear.value?.id).toBe('ay-2026')
    expect(captured.workflow?.selectedTargetYear.value?.id).toBe('ay-2027')

    const workflow = captured.workflow!
    workflow.selectedClass.value = 'VII A'
    await workflow.executePromotion()
    workflow.handleDone()
    await flushPromises()
    expect.soft(router.currentRoute.value.path).toBe('/')
    expect.soft(workflow.selectedClass.value).toBe('')
    expect(workflow.showResultDialog.value).toBe(false)
    expect(recommend).toHaveBeenCalledTimes(2)

    captured.workflow!.sourceAcademicYearId.value = 'ay-2027'
    await nextTick()

    expect(captured.workflow?.targetAcademicYearId.value).toBe('')
    expect(captured.workflow?.selectedSourceYear.value?.id).toBe('ay-2027')
    expect(captured.workflow?.selectedTargetYear.value).toBeNull()
  })
})
