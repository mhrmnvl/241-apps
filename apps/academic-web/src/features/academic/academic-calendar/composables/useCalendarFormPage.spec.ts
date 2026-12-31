// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { useForm } from '@mts241alikhlash/ui/form'
import { academicCalendarTypeApi } from '@/features/academic/academic-calendar-type'
import { academicYearApi } from '@/features/academic/academic-year'
import { academicCalendarApi } from '../api/academicCalendarApi'
import CalendarFormFields from '../components/CalendarFormFields.vue'
import type { CalendarEventData } from '../types'
import { useCalendarFormPage } from './useCalendarFormPage'

const SAMPLE_EVENT: CalendarEventData = {
  id: 'cal-1',
  academicYearId: 'ay-99',
  semesterId: null,
  title: 'Pembagian Rapor',
  typeId: 'type-99',
  startDate: '2026-12-19',
  endDate: '2026-12-19',
  startTime: '08:00',
  endTime: '11:00',
  description: null,
  academicYear: { id: 'ay-99', name: '2026/2027', isActive: true },
  semester: null,
  type: { id: 'type-99', name: 'Evaluasi' },
  classrooms: [],
  isPublic: false,
}

describe('useCalendarFormPage permission-gated lookups (Spec 6 #3)', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
  })

  it('skips /academic-calendar-types when user lacks academic-calendar-types.read', async () => {
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'user-1',
      username: 'curriculum-staff',
      isActive: true,
      name: 'Staf Kurikulum',
      roles: [],
      permissions: ['academic-calendars.create', 'academic-years.read'],
    })

    const typeSpy = vi
      .spyOn(academicCalendarTypeApi, 'list')
      .mockResolvedValue([])
    const yearSpy = vi
      .spyOn(academicYearApi, 'list')
      .mockResolvedValue([
        { id: 'ay-1', name: '2026/2027', startYear: 2026, isActive: true },
      ])

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/academic/education-calendar/manage/create',
          name: 'academic-calendar-create',
          component: { template: '<div />' },
        },
        {
          path: '/academic/education-calendar/manage',
          name: 'academic-calendar-manage',
          component: { template: '<div />' },
        },
      ],
    })
    await router.push('/academic/education-calendar/manage/create')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const captured = { canReadCalendarTypes: true }
    const Host = defineComponent({
      setup() {
        const state = useCalendarFormPage()
        captured.canReadCalendarTypes = state.canReadCalendarTypes.value
        return () => h('div')
      },
    })

    mount(Host, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient }]],
      },
    })

    await vi.waitFor(() => {
      expect(yearSpy).toHaveBeenCalledTimes(1)
    })

    expect(typeSpy).not.toHaveBeenCalled()
    expect(captured.canReadCalendarTypes).toBe(false)
  })

  it('skips /academic-years on edit when lacking academic-years.read and preserves existing academicYearId and type', async () => {
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'user-2',
      username: 'editor-limited',
      isActive: true,
      name: 'Editor Terbatas',
      roles: [],
      permissions: ['academic-calendars.read', 'academic-calendars.update'],
    })

    const typeSpy = vi
      .spyOn(academicCalendarTypeApi, 'list')
      .mockResolvedValue([])
    const yearSpy = vi.spyOn(academicYearApi, 'list').mockResolvedValue([])
    const getSpy = vi
      .spyOn(academicCalendarApi, 'getById')
      .mockResolvedValue(SAMPLE_EVENT)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/academic/education-calendar/manage/:id/edit',
          name: 'academic-calendar-edit',
          component: { template: '<div />' },
        },
        {
          path: '/academic/education-calendar/manage',
          name: 'academic-calendar-manage',
          component: { template: '<div />' },
        },
      ],
    })
    await router.push('/academic/education-calendar/manage/cal-1/edit')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const holder: { state?: ReturnType<typeof useCalendarFormPage> } = {}
    const Host = defineComponent({
      setup() {
        holder.state = useCalendarFormPage()
        return () => h('div')
      },
    })

    mount(Host, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient }]],
      },
    })

    await vi.waitFor(() => {
      expect(getSpy).toHaveBeenCalledWith('cal-1')
      expect(holder.state?.values.academicYearId).toBe('ay-99')
    })

    expect(typeSpy).not.toHaveBeenCalled()
    expect(yearSpy).not.toHaveBeenCalled()
    expect(holder.state?.selectableTypes.value).toEqual([
      { id: 'type-99', name: 'Evaluasi' },
    ])
  })

  it('renders Indonesian permission notice in CalendarFormFields when calendar types cannot be loaded', () => {
    const Host = defineComponent({
      setup() {
        useForm({
          initialValues: {
            title: '',
            description: '',
            typeId: '',
            startDate: '',
            endDate: '',
            startTime: '',
            endTime: '',
            academicYearId: '',
          },
        })
        return () =>
          h(CalendarFormFields, {
            selectableTypes: [],
            canReadCalendarTypes: false,
            canReadAcademicYears: true,
            isPublic: false,
            isEditMode: false,
            disabled: false,
            dateRangeValue: { start: '', end: '' },
          })
      },
    })

    const wrapper = mount(Host)

    const notice = wrapper.find(
      '[data-testid="calendar-type-permission-notice"]',
    )
    expect(notice.exists()).toBe(true)
    expect(notice.text()).toContain('Daftar kategori agenda tidak dapat dimuat')
  })
})
