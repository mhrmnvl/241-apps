// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { flushPromises, mount } from '@vue/test-utils'
import { h } from 'vue'
import { expect, it, vi } from 'vitest'
import { semesterApi } from '@/features/academic/semester'
import { academicYearApi } from '../api/academicYearApi'
import AcademicYearView from './AcademicYearView.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

it('names the outgoing year and waits for an explicit choice of semester', async () => {
  const old = { id: 'old', name: '2025/2026', startYear: 2025, isActive: false }
  const active = {
    id: 'active',
    name: '2026/2027',
    startYear: 2026,
    isActive: true,
  }
  vi.spyOn(academicYearApi, 'list').mockResolvedValue([old, active])
  vi.spyOn(academicYearApi, 'activate').mockResolvedValue({
    ...old,
    isActive: true,
  })
  vi.spyOn(semesterApi, 'list').mockResolvedValue([
    {
      id: 'even',
      typeId: 't',
      academicYearId: old.id,
      academicYear: old,
      type: { id: 't', name: 'Genap', code: 'EVEN', sequence: 2 },
      isActive: false,
    },
  ])
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(TooltipProvider, {
    slots: { default: () => h(AcademicYearView) },
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    attachTo: document.body,
  })
  try {
    await flushPromises()
    wrapper.get('table').getComponent(ActionCell).vm.$emit('manage')
    await flushPromises()
    const dialog = document.querySelector(
      '[role="dialog"], [role="alertdialog"]',
    )
    expect(dialog?.textContent).toContain('2026/2027')
    expect(dialog?.textContent).toContain('2025/2026')
    expect(academicYearApi.activate).not.toHaveBeenCalled()
    const submit = dialog?.querySelector<HTMLButtonElement>(
      'button[type="submit"]',
    )
    expect(submit?.disabled).toBe(true)
    dialog?.querySelector<HTMLInputElement>('input[value="even"]')?.click()
    await flushPromises()
    submit?.click()
    await flushPromises()
    expect(academicYearApi.activate).toHaveBeenCalledWith(
      'old',
      'even',
      'active',
    )
  } finally {
    wrapper.unmount()
    queryClient.clear()
    vi.restoreAllMocks()
  }
})
