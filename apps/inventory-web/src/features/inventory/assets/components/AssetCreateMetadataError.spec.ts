// @vitest-environment happy-dom
import { computed, ref } from 'vue'
import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import { EMPTY_INVENTORY_METADATA } from '../../reference-data/types'
import AssetCreateView from '../views/AssetCreateView.vue'

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: vi.fn() }),
}))

vi.mock('@tanstack/vue-query', () => ({
  useMutation: () => ({
    isPending: ref(false),
    mutateAsync: vi.fn(),
  }),
  useQueryClient: () => ({ invalidateQueries: vi.fn() }),
}))

vi.mock('../../reference-data/composables/useInventoryMetadata', () => ({
  useInventoryMetadata: () => ({
    metadata: computed(() => EMPTY_INVENTORY_METADATA),
    isPending: ref(false),
    isFetching: ref(false),
    isError: ref(true),
    errorMessage: computed(
      () => 'Anda tidak memiliki izin membaca data referensi inventaris.',
    ),
    refetch: vi.fn(),
  }),
}))

describe('AssetCreateView cross-permission metadata error', () => {
  it('renders inline alert and disables form submission when metadata fails with 403', () => {
    const wrapper = mount(AssetCreateView)
    expect(wrapper.text()).toContain(
      'Anda tidak memiliki izin membaca data referensi inventaris.',
    )
    const submitButton = wrapper.find('button[type="submit"]')
    expect(submitButton.exists()).toBe(true)
    expect((submitButton.element as HTMLButtonElement).disabled).toBe(true)
  })
})
