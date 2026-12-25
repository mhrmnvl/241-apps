// @vitest-environment happy-dom
import { computed, ref } from 'vue'
import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import { EMPTY_INVENTORY_METADATA } from '../../reference-data/types'
import LoanCreateView from '../views/LoanCreateView.vue'

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: vi.fn() }),
}))

vi.mock('../../reference-data/composables/useInventoryMetadata', () => ({
  useInventoryMetadata: () => ({
    metadata: computed(() => EMPTY_INVENTORY_METADATA),
    isPending: ref(false),
    isError: ref(false),
    errorMessage: computed(() => null),
    refetch: vi.fn(),
  }),
}))

vi.mock('../composables/useLoanCreate', () => ({
  useLoanCreate: () => ({
    page: ref(1),
    pageSize: ref(20),
    search: ref(''),
    units: computed(() => []),
    totalItems: computed(() => 0),
    isPending: ref(false),
    isFetching: ref(false),
    loadError: computed(
      () => 'Anda tidak memiliki izin membaca daftar unit aset.',
    ),
    refetch: vi.fn(),
    selection: {
      selectedItems: computed(() => []),
      selectedCount: computed(() => 0),
      isSelected: () => false,
      toggleOne: vi.fn(),
      toggleAll: vi.fn(),
      clear: vi.fn(),
    },
    createMutation: {
      isPending: ref(false),
      mutateAsync: vi.fn(),
    },
  }),
}))

describe('LoanCreateView cross-permission unit load error', () => {
  it('shows inline error alert and disables submit when lendable units fail with 403', () => {
    const wrapper = mount(LoanCreateView)
    expect(wrapper.text()).toContain(
      'Anda tidak memiliki izin membaca daftar unit aset.',
    )
    const submitButton = wrapper.find('button[type="submit"]')
    expect(submitButton.exists()).toBe(true)
    expect((submitButton.element as HTMLButtonElement).disabled).toBe(true)
  })
})
