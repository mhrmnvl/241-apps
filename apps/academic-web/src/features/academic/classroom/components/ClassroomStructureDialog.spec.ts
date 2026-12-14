// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import ClassroomStructureDialog from './ClassroomStructureDialog.vue'

describe('ClassroomStructureDialog degraded employee permission', () => {
  it('shows permission notice when employees.read is unavailable without crashing', () => {
    const wrapper = mount(ClassroomStructureDialog, {
      props: {
        open: true,
        employees: [],
        canReadEmployees: false,
        currentSupervisorLabel: 'Ustadz Ahmad',
        enrollments: [],
        classroomStructure: null,
        currentEmployeeId: 'emp-1',
        isSaving: false,
      },
      global: {
        stubs: {
          Dialog: { template: '<div><slot /></div>' },
          DialogContent: { template: '<div><slot /></div>' },
          DialogHeader: { template: '<div><slot /></div>' },
          DialogTitle: { template: '<div><slot /></div>' },
          DialogDescription: { template: '<div><slot /></div>' },
          DialogBody: { template: '<div><slot /></div>' },
          DialogFooter: { template: '<div><slot /></div>' },
        },
      },
    })

    expect(
      wrapper
        .find('[data-testid="structure-employee-permission-notice"]')
        .exists(),
    ).toBe(true)
    expect(wrapper.text()).toContain('Ustadz Ahmad')
  })
})
