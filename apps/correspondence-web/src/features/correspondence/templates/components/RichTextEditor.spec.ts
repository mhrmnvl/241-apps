// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import RichTextEditor from './RichTextEditor.vue'

function mountRichEditor(
  initial = '<p>Kepada wali santri,</p>',
  placeholders: readonly { token: string; label: string }[] = [
    { token: '{{nama_siswa}}', label: 'Nama Siswa' },
    { token: '{{nisn}}', label: 'NISN' },
  ],
) {
  const wrapper = mount(RichTextEditor, {
    props: {
      modelValue: initial,
      'onUpdate:modelValue': (value: string) =>
        wrapper.setProps({ modelValue: value }),
      label: 'Isi Template Surat',
      placeholders,
    },
  })
  return wrapper
}

describe('RichTextEditor', () => {
  it('inserts exact placeholder token into modelValue when chip is clicked', async () => {
    const wrapper = mountRichEditor('<p>Nama: </p>')
    await flushPromises()

    const chip = wrapper.get('[data-testid="placeholder-chip-{{nama_siswa}}"]')
    expect(chip.text()).toContain('{{nama_siswa}}')

    await chip.trigger('click')
    await flushPromises()

    expect(wrapper.props('modelValue')).toContain('{{nama_siswa}}')
    wrapper.unmount()
  })

  it('syncs external modelValue updates and disables placeholder chips when disabled', async () => {
    const wrapper = mountRichEditor('<p>Awal</p>')
    await flushPromises()

    await wrapper.setProps({ modelValue: '<p>Diperbarui</p>', disabled: true })
    await flushPromises()

    expect(wrapper.text()).toContain('Diperbarui')
    const chip = wrapper.get('[data-testid="placeholder-chip-{{nisn}}"]')
    expect((chip.element as HTMLButtonElement).disabled).toBe(true)

    await chip.trigger('click')
    await flushPromises()
    expect(wrapper.props('modelValue')).toBe('<p>Diperbarui</p>')
    wrapper.unmount()
  })

  it('omits unsupported subscript and superscript buttons while keeping supported formatting actions', async () => {
    const wrapper = mountRichEditor('<p>Isi surat</p>')
    await flushPromises()

    expect(wrapper.find('button[aria-label="Tebal"]').exists()).toBe(true)
    expect(wrapper.find('button[aria-label="Miring"]').exists()).toBe(true)
    expect(wrapper.find('button[aria-label="Garis bawah"]').exists()).toBe(true)
    expect(wrapper.find('button[aria-label="Daftar poin"]').exists()).toBe(true)
    expect(wrapper.find('button[aria-label="Daftar bernomor"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('button[aria-label="Sisipkan tabel"]').exists()).toBe(
      true,
    )
    expect(
      wrapper.find('button[aria-label="Pangkat (superskrip)"]').exists(),
    ).toBe(false)
    expect(
      wrapper.find('button[aria-label="Indeks (subskrip)"]').exists(),
    ).toBe(false)
    wrapper.unmount()
  })

  it('exposes insertPlaceholder method for programmatic insertion', async () => {
    const wrapper = mountRichEditor('<p>Nomor: </p>')
    await flushPromises()

    wrapper.vm.insertPlaceholder('{{nisn}}')
    await flushPromises()

    expect(wrapper.props('modelValue')).toContain('{{nisn}}')
    wrapper.unmount()
  })
})
