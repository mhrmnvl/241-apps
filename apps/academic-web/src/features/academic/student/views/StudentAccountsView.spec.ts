// @vitest-environment happy-dom
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { mount } from '@vue/test-utils'
import { h } from 'vue'
import { expect, it, vi } from 'vitest'
import StudentAccountsView from './StudentAccountsView.vue'

const toggleActive = vi.fn()
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))
vi.mock('../composables/useStudents', () => ({
  useStudents: () => ({
    students: [
      {
        id: 'p1',
        user: { username: 'pupil', isActive: true },
        enrollments: [],
      },
    ],
    totalStudents: 1,
    grades: [],
    page: 1,
    pageSize: 20,
    search: { value: '' },
    toggleActive,
  }),
}))

it('allows disabling an account but never offers pupil deletion even with both permissions', () => {
  const wrapper = mount(TooltipProvider, {
    slots: { default: () => h(StudentAccountsView) },
  })
  const action = wrapper.get('table').getComponent(ActionCell)
  expect(action.props()).toMatchObject({ manageLabel: 'Nonaktifkan' })
  action.vm.$emit('manage')
  expect(toggleActive).toHaveBeenCalledWith({ id: 'p1', isActive: false })
  expect(action.props()).toMatchObject({ hideDelete: true })
  wrapper.unmount()
})
