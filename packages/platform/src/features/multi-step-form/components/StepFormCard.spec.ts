// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import StepFormCard from './StepFormCard.vue'

function mountCard(props: Record<string, unknown> = {}) {
  return mount(StepFormCard, {
    props: {
      title: 'Tambah Siswa Baru',
      backLabel: 'Kembali ke daftar siswa',
      submitLabel: 'Simpan Siswa',
      steps: [
        { value: 1, title: 'Profil' },
        { value: 2, title: 'Ringkasan' },
      ],
      activeStep: 1,
      mobileVisibleStepValues: [1, 2],
      submitting: false,
      ...props,
    },
    slots: { default: '<p>isi langkah</p>' },
  })
}

function button(wrapper: ReturnType<typeof mountCard>, text: string) {
  return wrapper.findAll('button').find((item) => item.text() === text)
}

describe('StepFormCard', () => {
  it('offers cancel and next on the first step', async () => {
    const wrapper = mountCard()
    expect(wrapper.text()).toContain('Tambah Siswa Baru')
    expect(wrapper.text()).toContain('isi langkah')
    expect(button(wrapper, 'Simpan Siswa')).toBeUndefined()
    await button(wrapper, 'Batal')!.trigger('click')
    await button(wrapper, 'Lanjut')!.trigger('click')
    expect(wrapper.emitted('back')).toHaveLength(1)
    expect(wrapper.emitted('next')).toHaveLength(1)
  })

  it('offers back and submit on the last step and locks them while saving', async () => {
    const wrapper = mountCard({ activeStep: 2 })
    expect(button(wrapper, 'Kembali')).toBeDefined()
    await button(wrapper, 'Simpan Siswa')!.trigger('click')
    expect(wrapper.emitted('submit')).toHaveLength(1)

    await wrapper.setProps({ submitting: true })
    const saving = button(wrapper, 'Menyimpan...')!
    expect(saving.attributes('disabled')).toBeDefined()
    expect(button(wrapper, 'Kembali')!.attributes('disabled')).toBeDefined()
  })

  it('returns to the list from the header', async () => {
    const wrapper = mountCard()
    await wrapper.get('[aria-label="Kembali ke daftar siswa"]').trigger('click')
    expect(wrapper.emitted('leave')).toHaveLength(1)
  })
})
