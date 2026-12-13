// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { academicSettingApi } from '../api/academicSettingApi'
import { FALLBACK_PASSING_SCORE } from '../constants/passing-score'
import { DEFAULT_WEEKLY_HOLIDAY } from '../constants/weekdays'
import {
  ACADEMIC_SETTING_QUERY_KEY,
  useAcademicSetting,
} from './useAcademicSetting'

function mountSetting(permissions: string[] = ['academic-settings.read']) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'user-1',
    identifier: 'tester',
    isActive: true,
    name: 'Pengguna Uji',
    roles: [],
    permissions,
  })

  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
      mutations: { retry: false },
    },
  })

  let state: ReturnType<typeof useAcademicSetting> | undefined
  const Host = defineComponent({
    setup() {
      state = useAcademicSetting()
      return {}
    },
    template: '<div />',
  })

  const wrapper = mount(Host, {
    global: {
      plugins: [pinia, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, queryClient, state: state! }
}

describe('useAcademicSetting', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('loads settings via TanStack Query, tracks dirty and KKM validity, saves, and resets', async () => {
    const initial = {
      id: 'set-1',
      weeklyHolidays: [0],
      defaultPassingScore: 75,
      schoolName: 'MTs Persis 241 Al-Ikhlash',
      schoolAddress: 'Jl. Madrasah No. 1',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    }
    const updated = {
      ...initial,
      weeklyHolidays: [0, 6],
      defaultPassingScore: 80,
      schoolName: 'MTs Persis 241',
      schoolAddress: null,
    }

    vi.spyOn(academicSettingApi, 'getAcademicSetting').mockResolvedValue(
      initial,
    )
    const updateSpy = vi
      .spyOn(academicSettingApi, 'updateAcademicSetting')
      .mockResolvedValue(updated)

    const { queryClient, state } = mountSetting([
      'academic-settings.read',
      'academic-settings.update',
    ])
    const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
    await flushPromises()

    expect(state.loading.value).toBe(false)
    expect(state.isDirty.value).toBe(false)
    expect(state.isValid.value).toBe(true)
    expect(state.draftHolidays.value).toEqual([0])
    expect(state.draftPassingScore.value).toBe(75)
    expect(state.draftSchoolName.value).toBe('MTs Persis 241 Al-Ikhlash')

    state.setPassingScore(0)
    expect(state.isValid.value).toBe(false)
    state.setPassingScore(101)
    expect(state.isValid.value).toBe(false)
    state.setPassingScore(80)
    expect(state.isValid.value).toBe(true)
    expect(state.isDirty.value).toBe(true)

    state.toggleHoliday(6)
    expect(state.draftHolidays.value).toEqual([0, 6])

    state.reset()
    expect(state.draftHolidays.value).toEqual([0])
    expect(state.draftPassingScore.value).toBe(75)
    expect(state.isDirty.value).toBe(false)

    state.toggleHoliday(6)
    state.setPassingScore(80)
    state.draftSchoolName.value = '  MTs Persis 241  '
    state.draftSchoolAddress.value = '   '

    await state.save()
    await flushPromises()

    expect(updateSpy).toHaveBeenCalledWith({
      weeklyHolidays: [0, 6],
      defaultPassingScore: 80,
      schoolName: 'MTs Persis 241',
      schoolAddress: null,
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ACADEMIC_SETTING_QUERY_KEY,
    })
    expect(state.isDirty.value).toBe(false)
  })

  it('skips fetching and preserves defaults without stuck loading when user lacks academic-settings.read', async () => {
    const getSpy = vi.spyOn(academicSettingApi, 'getAcademicSetting')

    const { state } = mountSetting(['academic-calendars.read'])
    await flushPromises()

    expect(getSpy).not.toHaveBeenCalled()
    expect(state.loading.value).toBe(false)
    expect(state.loadError.value).toBeNull()
    expect(state.weeklyHolidays.value).toEqual([DEFAULT_WEEKLY_HOLIDAY])
    expect(state.defaultPassingScore.value).toBe(FALLBACK_PASSING_SCORE)
    expect(state.draftHolidays.value).toEqual([DEFAULT_WEEKLY_HOLIDAY])
    expect(state.draftPassingScore.value).toBe(FALLBACK_PASSING_SCORE)

    await state.refetch()
    expect(getSpy).not.toHaveBeenCalled()
  })
})
