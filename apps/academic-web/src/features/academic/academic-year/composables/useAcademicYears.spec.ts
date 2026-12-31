// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { academicYearApi } from '../api/academicYearApi'
import type { AcademicYear } from '../types'
import { ACADEMIC_YEARS_QUERY_KEY, useAcademicYears } from './useAcademicYears'

describe('useAcademicYears', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
  })

  it('updates a year without changing the active period', async () => {
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'user-1',
      username: 'admin',
      isActive: true,
      name: 'Admin',
      roles: [],
      permissions: ['academic-years.read', 'academic-years.update'],
    })

    const existing: AcademicYear = {
      id: 'ay-1',
      name: '2026/2027',
      startYear: 2026,
      isActive: false,
    }

    vi.spyOn(academicYearApi, 'list').mockResolvedValue([existing])
    vi.spyOn(academicYearApi, 'update').mockResolvedValue({
      ...existing,
      name: '2026/2027 Revisi',
    })
    vi.spyOn(academicYearApi, 'activate').mockRejectedValue(
      new Error('Gagal mengaktifkan'),
    )

    const queryClient = new QueryClient({
      defaultOptions: {
        queries: { retry: false },
        mutations: { retry: false },
      },
    })
    const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')

    const captured: { composable?: ReturnType<typeof useAcademicYears> } = {}
    const Host = defineComponent({
      setup() {
        captured.composable = useAcademicYears()
        return () => h('div')
      },
    })

    mount(Host, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
      },
    })

    await captured.composable!.saveAcademicYear(existing, {
      name: '2026/2027 Revisi',
      startYear: 2026,
    })
    expect(academicYearApi.activate).not.toHaveBeenCalled()
    expect(academicYearApi.update).toHaveBeenCalledWith(existing.id, {
      name: '2026/2027 Revisi',
      startYear: 2026,
    })

    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ACADEMIC_YEARS_QUERY_KEY,
    })
  })
})
