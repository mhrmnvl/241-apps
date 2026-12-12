// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { describe, expect, it } from 'vitest'
import { z } from 'zod'
import { FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input as TextInput } from '@mts241alikhlash/ui/input'
import AdmissionField from './AdmissionField.vue'

describe('AdmissionField', () => {
  it('wraps FloatingField with admission-field styling and displays validation errors', async () => {
    const wrapper = mount(
      defineComponent({
        components: { AdmissionField, FormControl, TextInput },
        setup() {
          const { handleSubmit } = useForm({
            validationSchema: z.object({
              fullName: z.string().min(1, 'Nama wajib diisi'),
            }),
            initialValues: { fullName: '' },
          })
          return { onSubmit: handleSubmit(() => undefined) }
        },
        template: `
          <form @submit.prevent="onSubmit">
            <AdmissionField v-slot="{ componentField }" name="fullName" label="Nama Lengkap" required>
              <FormControl>
                <TextInput v-bind="componentField" />
              </FormControl>
            </AdmissionField>
            <button type="submit">Kirim</button>
          </form>
        `,
      }),
    )

    expect(wrapper.find('.admission-field').exists()).toBe(true)
    expect(wrapper.text()).toContain('Nama Lengkap')

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.text()).toContain('Nama wajib diisi')
    expect(wrapper.find('.admission-field.ff-error').exists()).toBe(true)
    wrapper.unmount()
  })
})
