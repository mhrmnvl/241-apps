// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { outgoingService } from '@/features/correspondence/outgoing/services/outgoingService'
import SignerFormDialog from './SignerFormDialog.vue'

const employee = {
  id: '44444444-4444-4444-8444-444444444444',
  userId: '55555555-5555-4555-8555-555555555555',
  name: 'Nama Pegawai',
  nip: '1980',
  positions: ['Kepala Madrasah'],
}

vi.mock('@/features/correspondence/outgoing/services/outgoingService', () => ({
  outgoingService: { searchEmployees: vi.fn() },
}))

it('takes name and NIP of the chosen employee and locks them', async () => {
  vi.mocked(outgoingService.searchEmployees).mockResolvedValue({
    items: [employee],
    degraded: false,
  })
  const wrapper = mount(SignerFormDialog, {
    props: { open: true, editing: null },
    global: {
      plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      stubs: {
        FormDialog: {
          emits: ['submit'],
          template: '<form @submit.prevent="$emit(\'submit\')"><slot /></form>',
        },
        SignerSignatureUpload: true,
      },
    },
  })
  await flushPromises()
  const name = wrapper.get<HTMLInputElement>('input[name="name"]')
  expect(name.element.disabled).toBe(false)

  await wrapper
    .get(`[data-testid="directory-select-employee-${employee.id}"]`)
    .trigger('click')
  await flushPromises()
  expect(name.element.value).toBe('Nama Pegawai')
  expect(name.element.disabled).toBe(true)
  expect(
    wrapper.get<HTMLInputElement>('input[name="nip"]').element.disabled,
  ).toBe(true)

  await wrapper.get('form').trigger('submit')
  await flushPromises()
  expect(wrapper.emitted('create')?.[0]?.[0]).toMatchObject({
    data: {
      employeeId: employee.id,
      name: 'Nama Pegawai',
      nip: '1980',
      title: 'Kepala Madrasah',
    },
  })

  await wrapper.get('[data-testid="signer-unlink-employee"]').trigger('click')
  await flushPromises()
  expect(name.element.disabled).toBe(false)
  expect(name.element.value).toBe('Nama Pegawai')
  wrapper.unmount()
})
