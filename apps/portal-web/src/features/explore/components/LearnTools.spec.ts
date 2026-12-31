// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import ArabicNumbers from './ArabicNumbers.vue'
import AtomCards from './AtomCards.vue'
import ShapeLab from './ShapeLab.vue'
import UnitConverter from './UnitConverter.vue'

afterEach(() => {
  vi.restoreAllMocks()
})

describe('study desk', () => {
  it('measures another shape and hides the height of a circle', async () => {
    const wrapper = mount(ShapeLab)
    expect(wrapper.get('[role="status"]').text()).toContain('Luas 96 cm²')
    await buttonNamed(wrapper, 'Segitiga').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toContain('Luas 48 cm²')
    await buttonNamed(wrapper, 'Lingkaran').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toContain('Luas 113,1 cm²')
    expect(wrapper.findAll('[role="slider"]')).toHaveLength(1)
  })

  it('keeps matching units when the kind of measure changes', async () => {
    const wrapper = mount(UnitConverter)
    expect(wrapper.get('[role="status"]').text()).toBe('1.000 m')
    await buttonNamed(wrapper, 'Berat').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toBe('1.000.000.000 mg')
    await wrapper.get('input').setValue('')
    expect(wrapper.get('[role="status"]').text()).toBe('Tulis angkanya dulu.')
  })

  it('keeps the question until the number is read right', async () => {
    vi.spyOn(Math, 'random').mockReturnValue(0.5)
    const wrapper = mount(ArabicNumbers)
    const answer = async (text: string) => {
      await wrapper.get('form input').setValue(text)
      await wrapper.get('form').trigger('submit')
    }
    expect(wrapper.get('.digit-asked').text()).toBe('٥٥٠')
    await answer('505')
    expect(wrapper.get('[role="status"]').text()).toContain('Belum tepat')
    for (let turn = 0; turn < 5; turn += 1) await answer('550')
    expect(wrapper.emitted('done')).toHaveLength(1)
  })

  it('draws every electron of the chosen atom', async () => {
    const wrapper = mount(AtomCards)
    await wrapper.get('[aria-label="Natrium, nomor 11"]').trigger('click')
    expect(wrapper.findAll('.atom-electron')).toHaveLength(11)
    expect(wrapper.findAll('.atom-shell')).toHaveLength(3)
    expect(wrapper.get('[role="status"]').text()).toContain('2, 8, 1')
  })
})
