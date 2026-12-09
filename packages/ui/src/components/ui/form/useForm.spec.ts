// @vitest-environment happy-dom
import { defineComponent, h, ref } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import { z } from 'zod'
import { Input } from '../input'
import FloatingField from './FloatingField.vue'
import FormControl from './FormControl.vue'
import { useForm } from './useForm'

describe('useForm (Standard Schema / Zod)', () => {
  it('validates directly with a Zod schema, updates aria-invalid, and clears error on fix', async () => {
    const onSubmitted = vi.fn()
    const schema = z.object({
      title: z.string().trim().min(1, 'Judul wajib diisi'),
    })

    const Host = defineComponent({
      setup() {
        const { handleSubmit } = useForm({
          validationSchema: schema,
          initialValues: { title: '' },
        })
        const onSubmit = handleSubmit((values) => onSubmitted(values))
        return () =>
          h('form', { onSubmit }, [
            h(
              FloatingField,
              { name: 'title', label: 'Judul', required: true },
              {
                default: (slot: { componentField: Record<string, unknown> }) =>
                  h(FormControl, null, {
                    default: () => h(Input, slot.componentField),
                  }),
              },
            ),
          ])
      },
    })

    const wrapper = mount(Host)
    const input = wrapper.get('input[name="title"]')

    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(onSubmitted).not.toHaveBeenCalled()
    expect(input.attributes('aria-invalid')).toBe('true')
    expect(wrapper.text()).toContain('Judul wajib diisi')

    await input.setValue('  Fiqih Dasar  ')
    await flushPromises()
    expect(input.attributes('aria-invalid')).toBe('false')

    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(onSubmitted).toHaveBeenCalledWith({ title: 'Fiqih Dasar' })
    wrapper.unmount()
  })

  it('preserves values when conditional fields unmount', async () => {
    const showFee = ref(true)
    const onSubmitted = vi.fn()
    const schema = z.object({
      condition: z.enum(['GOOD', 'DAMAGED']),
      damageFeeRupiah: z.number().int().min(0),
    })

    const Host = defineComponent({
      setup() {
        const { handleSubmit } = useForm({
          validationSchema: schema,
          initialValues: { condition: 'GOOD' as const, damageFeeRupiah: 0 },
        })
        const onSubmit = handleSubmit((values) => onSubmitted(values))
        return () =>
          h('form', { onSubmit }, [
            showFee.value
              ? h(
                  FloatingField,
                  { name: 'damageFeeRupiah', label: 'Biaya' },
                  { default: () => h('div') },
                )
              : null,
          ])
      },
    })

    const wrapper = mount(Host)
    showFee.value = false
    await flushPromises()

    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(onSubmitted).toHaveBeenCalledWith({
      condition: 'GOOD',
      damageFeeRupiah: 0,
    })
    wrapper.unmount()
  })
})
