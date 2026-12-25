// @vitest-environment happy-dom
import { computed, ref } from 'vue'
import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import { EMPTY_INVENTORY_METADATA } from '../../reference-data/types'
import ReturnLoanDialog from './ReturnLoanDialog.vue'

type RequireReadOption = (() => boolean) | boolean | undefined
const capturedRequireRead: RequireReadOption[] = []

vi.mock('../../reference-data/composables/useInventoryMetadata', () => ({
  useInventoryMetadata: (options?: {
    requireRead?: (() => boolean) | boolean
  }) => {
    capturedRequireRead.push(options?.requireRead)
    return {
      metadata: computed(() => EMPTY_INVENTORY_METADATA),
      isPending: ref(false),
      isFetching: ref(false),
      isError: ref(false),
      errorMessage: computed(() => null),
      refetch: vi.fn(),
    }
  },
}))

describe('ReturnLoanDialog lazy metadata requirement', () => {
  it('only enables requireRead when the dialog is open', async () => {
    capturedRequireRead.length = 0
    const wrapper = mount(ReturnLoanDialog, {
      props: {
        open: false,
        loan: null,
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

    expect(capturedRequireRead).toHaveLength(1)
    const arg = capturedRequireRead[0]
    expect(typeof arg).toBe('function')
    expect((arg as () => boolean)()).toBe(false)

    await wrapper.setProps({ open: true })
    expect((arg as () => boolean)()).toBe(true)
  })
})
