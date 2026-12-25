// @vitest-environment happy-dom
import { expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import LoginHero from './LoginHero.vue'

it('downloads one photo at a time, and none while the panel is hidden', async () => {
  const wrapper = mount(LoginHero)
  const photos = () =>
    wrapper.findAll('img').filter((image) => image.attributes('src'))

  expect(photos()).toHaveLength(1)
  expect(photos()[0].attributes('loading')).toBe('lazy')

  await wrapper.get('[aria-label="Foto berikutnya"]').trigger('click')

  expect(photos()).toHaveLength(2)
  expect(photos()[1].classes()).toContain('opacity-100')
})
