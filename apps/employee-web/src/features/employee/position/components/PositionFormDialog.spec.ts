// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { Select } from '@mts241alikhlash/ui/select'
import PositionFormDialog from './PositionFormDialog.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

it('keeps, changes and clears the official position', async () => {
  const wrapper = mount(PositionFormDialog, {
    props: {
      open: true,
      isSaving: false,
      errorMessage: null,
      initialData: {
        id: 'p-1',
        name: 'Kepala Madrasah',
        code: 'PRINCIPAL' as const,
        isActive: true,
        category: { id: 'cat-1', code: 'LEADERSHIP', name: 'Pimpinan' },
      },
    },
    global: {
      stubs: { DialogPortal: { template: '<div><slot /></div>' } },
      plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
  await flushPromises()
  const official = wrapper
    .findAllComponents(Select)
    .find((select) => select.props('modelValue') === 'PRINCIPAL')
  const submit = async () => {
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    return wrapper.emitted('submit')?.at(-1)?.[0]
  }

  expect(await submit()).toMatchObject({ code: 'PRINCIPAL' })
  official?.vm.$emit('update:modelValue', 'TREASURER')
  expect(await submit()).toMatchObject({ code: 'TREASURER' })
  official?.vm.$emit('update:modelValue', 'NONE')
  expect(await submit()).toMatchObject({ code: null })
  wrapper.unmount()
})
