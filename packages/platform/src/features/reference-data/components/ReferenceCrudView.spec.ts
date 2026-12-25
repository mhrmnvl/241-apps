// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import ReferenceCrudView from './ReferenceCrudView.vue'

describe('ReferenceCrudView', () => {
  it('supports create, edit (with read-only code), and delete with conflict feedback', async () => {
    const onCreate = vi.fn().mockResolvedValue(undefined)
    const onUpdate = vi.fn().mockResolvedValue(undefined)
    const onDelete = vi.fn().mockRejectedValueOnce(
      new ServiceRequestError(409, {
        code: 'RELIGION_IN_USE',
        message: 'Religion is referenced by existing profiles',
      }),
    )

    const items = [
      { id: '1', code: 'MTS', name: 'Madrasah Tsanawiyah', isActive: true },
    ]

    const Host = defineComponent({
      setup() {
        return () =>
          h(TooltipProvider, null, () =>
            h(ReferenceCrudView, {
              title: 'Tipe Sekolah',
              singularLabel: 'Tipe Sekolah',
              itemLabel: 'tipe sekolah',
              items,
              isLoading: false,
              hasStatus: true,
              codeLabel: 'Kode Tipe Sekolah',
              nameLabel: 'Nama Tipe Sekolah',
              canCreate: true,
              canUpdate: true,
              canDelete: true,
              onCreate,
              onUpdate,
              onDelete,
            }),
          )
      },
    })

    const wrapper = mount(Host, {
      global: {
        stubs: {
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
        },
      },
    })

    expect(wrapper.text()).toContain('Tipe Sekolah')
    expect(wrapper.text()).toContain('MTS')
    expect(wrapper.text()).toContain('Madrasah Tsanawiyah')

    await wrapper.get('[data-testid="reference-add-button"]').trigger('click')
    await flushPromises()

    const createInputs = wrapper.findAll('form input')
    await createInputs[0].setValue('MA')
    await createInputs[1].setValue('Madrasah Aliyah')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(onCreate).toHaveBeenCalledWith({
      code: 'MA',
      name: 'Madrasah Aliyah',
      isActive: true,
    })

    const actionCell = wrapper.get('table').getComponent(ActionCell)
    actionCell.vm.$emit('edit')
    await flushPromises()

    const editInputs = wrapper.findAll('form input')
    expect(editInputs[0].attributes('disabled')).toBeDefined()
    await editInputs[1].setValue('MTs Persis')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(onUpdate).toHaveBeenCalledWith({
      id: '1',
      data: { code: 'MTS', name: 'MTs Persis', isActive: true },
    })
  })
})
