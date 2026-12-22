// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { createMemoryHistory } from 'vue-router'
import { describe, expect, it } from 'vitest'
import { AppRoot } from '@mts241alikhlash/ui'
import { createGamesRouter } from '../router'

describe('games-web shell', () => {
  it('renders 241 Games hub with Kotak Bernomor card and Bank Soal link', async () => {
    const router = createGamesRouter(createMemoryHistory())
    await router.push('/')
    await router.isReady()

    const wrapper = mount(AppRoot, { global: { plugins: [router] } })

    expect(wrapper.text()).toContain('241 Games')
    expect(wrapper.text()).toContain('Kotak Bernomor')
    expect(wrapper.find('a[href="/bank-soal"]').exists()).toBe(true)
  })
})
