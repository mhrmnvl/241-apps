// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import LandingLogoSection from './LandingLogoSection.vue'

describe('meaning of the logo', () => {
  it('explains six shapes and two colors without anything to press', () => {
    const wrapper = mount(LandingLogoSection)
    expect(wrapper.get('h2').text()).toBe('Arti di balik logo kami')
    expect(
      wrapper.findAll('.logo-meaning h3').map((heading) => heading.text()),
    ).toEqual([
      "Al-Qur'an dan Sunnah",
      'Tiga gerbang',
      'Buku',
      'Santri',
      'Dua belas sinar',
      'Huruf A',
    ])
    expect(
      wrapper.findAll('.logo-color h4').map((heading) => heading.text()),
    ).toEqual(['Biru', 'Emas'])
    const drawings = wrapper.findAll('img').map((img) => img.attributes('src'))
    expect(new Set(drawings).size).toBe(8)
    expect(wrapper.find('button, a').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Contoh')
  })
})
