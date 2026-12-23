// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { useForm } from '@mts241alikhlash/ui/form'
import { expect, it } from 'vitest'
import { defineComponent, h } from 'vue'
import { z } from 'zod'
import PersonFields from './PersonFields.vue'

it('edits the fields a student and an employee share, NIK in digits only', async () => {
  let current: () => Record<string, unknown> = () => ({})
  const wrapper = mount(
    defineComponent(() => {
      const { values } = useForm({
        validationSchema: z.object({ name: z.string(), nik: z.string() }),
        initialValues: { name: '', nik: '' },
      })
      current = () => ({ ...values })
      return () => h(PersonFields)
    }),
  )
  for (const label of [
    'Nama Lengkap',
    'NIK (16 digit)',
    'Jenis Kelamin',
    'Tempat Lahir',
    'Tanggal Lahir',
    'Email',
    'No. HP',
  ]) {
    expect(wrapper.text()).toContain(label)
  }
  await wrapper.get('input[name="nik"]').setValue('32ab01')
  expect(current().nik).toBe('3201')
})
