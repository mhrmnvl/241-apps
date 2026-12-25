// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import WorkflowFormDialog from './WorkflowFormDialog.vue'

describe('WorkflowFormDialog', () => {
  it('promotes the new first step to mandatory when Step 1 is deleted', async () => {
    const wrapper = mount(WorkflowFormDialog, {
      props: {
        open: true,
        activeWorkflow: null,
        isSubmitting: false,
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

    const deleteButtons = wrapper.findAll('button[aria-label^="Hapus tahap"]')
    expect(deleteButtons).toHaveLength(2)
    await deleteButtons[0].trigger('click')

    const roleLabel = wrapper
      .findAll('label')
      .find((label) => label.text().includes('Kode role penyetuju tahap 1'))
    const roleInput = wrapper.find(`#${roleLabel?.attributes('for')}`)
    await roleInput.setValue('SARPRAS')

    expect(wrapper.text()).not.toContain('Tahap pertama tidak bisa opsional')
    const saveButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Simpan Alur'))
    expect(saveButton).toBeDefined()
    expect((saveButton?.element as HTMLButtonElement).disabled).toBe(false)
  })
})
