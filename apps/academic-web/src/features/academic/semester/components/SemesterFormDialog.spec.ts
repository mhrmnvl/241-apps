// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { academicYearApi } from '@/features/academic/academic-year'
import { semesterTypeApi } from '@/features/academic/semester-type'
import { semesterApi } from '../api/semesterApi'
import { useSemesters } from '../composables/useSemesters'
import SemesterFormDialog from './SemesterFormDialog.vue'

const DIALOG_STUBS = {
  Dialog: {
    props: ['open'],
    template: '<div v-if="open"><slot /></div>',
  },
  DialogContent: { template: '<div><slot /></div>' },
  DialogHeader: { template: '<div><slot /></div>' },
  DialogTitle: { template: '<h3><slot /></h3>' },
  DialogDescription: { template: '<p><slot /></p>' },
  DialogBody: { template: '<div><slot /></div>' },
  DialogFooter: { template: '<div><slot /></div>' },
}

describe('semester-type permission gating (Spec 6 #2)', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
  })

  it('does not fetch /semester-types when user lacks academic-calendar-types.read', async () => {
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'user-1',
      identifier: 'curriculum-staff',
      isActive: true,
      name: 'Staf Kurikulum',
      roles: [],
      permissions: [
        'semesters.read',
        'semesters.update',
        'academic-years.read',
      ],
    })

    const semesterSpy = vi.spyOn(semesterApi, 'list').mockResolvedValue([])
    const yearSpy = vi.spyOn(academicYearApi, 'list').mockResolvedValue([])
    const typeSpy = vi.spyOn(semesterTypeApi, 'list').mockResolvedValue([])

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const captured = { canReadSemesterTypes: true }
    const Host = defineComponent({
      setup() {
        const result = useSemesters()
        captured.canReadSemesterTypes = result.canReadSemesterTypes.value
        return () => h('div')
      },
    })

    mount(Host, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
      },
    })

    await vi.waitFor(() => {
      expect(semesterSpy).toHaveBeenCalledTimes(1)
      expect(yearSpy).toHaveBeenCalledTimes(1)
    })

    expect(typeSpy).not.toHaveBeenCalled()
    expect(captured.canReadSemesterTypes).toBe(false)
  })

  it('shows Indonesian permission notice in SemesterFormDialog when semester types cannot be loaded', () => {
    const wrapper = mount(SemesterFormDialog, {
      props: {
        open: true,
        academicYears: [{ id: 'ay-1', name: '2026/2027', isActive: true }],
        semesterTypes: [],
        canReadSemesterTypes: false,
      },
      global: {
        stubs: DIALOG_STUBS,
      },
    })

    const notice = wrapper.find(
      '[data-testid="semester-type-permission-notice"]',
    )
    expect(notice.exists()).toBe(true)
    expect(notice.text()).toContain('Daftar tipe semester tidak dapat dimuat')
  })
})
