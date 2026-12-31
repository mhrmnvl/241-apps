// @vitest-environment happy-dom
import { VueQueryPlugin } from '@tanstack/vue-query'
import { DOMWrapper, flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { buttonNamed } from '@/test/buttonNamed'
import LandingHeader from './LandingHeader.vue'

const page = new DOMWrapper(document.body)
const tops: Record<string, number> = {}

function openPageWith(content: string, path: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:page*', component: { template: content } }],
  })
  const wrapper = mount(
    {
      components: { LandingHeader },
      template: `<LandingHeader has-pill /><main id="main-content"><RouterView /></main>`,
    },
    { attachTo: document.body, global: { plugins: [router, VueQueryPlugin] } },
  )
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(
    function (this: Element) {
      const top = this.matches('.landing-header') ? tops.header : tops[this.id]
      return new DOMRect(0, top ?? 0, 100, 52)
    },
  )
  return router.push(path).then(() => ({ router, wrapper }))
}

async function scrollTo(places: Record<string, number>) {
  Object.assign(tops, places)
  window.dispatchEvent(new Event('scroll'))
  await flushPromises()
}

const LETTERS = 'surat'
const services = `<div>
  <section id="surat"><h2>Layanan surat</h2></section>
  <section id="dukung"><h2>Dukung madrasah</h2></section>
  <section id="unduhan"><h2>Unduhan</h2></section>
</div>`

afterEach(() => {
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

describe('pill', () => {
  it('appears once the header has left the screen', async () => {
    const { wrapper } = await openPageWith(services, '/services')
    await scrollTo({ header: 0 })
    expect(wrapper.get('.landing-pill').classes()).not.toContain(
      'landing-pill--shown',
    )
    await scrollTo({ header: -60 })
    expect(wrapper.get('.landing-pill').classes()).toContain(
      'landing-pill--shown',
    )
    wrapper.unmount()
  })

  it('names the part on the screen and never stands empty', async () => {
    const { wrapper } = await openPageWith(services, '/services')
    const name = () => wrapper.get('.pill-name').text()
    await scrollTo({ header: -60, [LETTERS]: 700, dukung: 1500, unduhan: 2500 })
    expect(name()).toBe('Surat')
    await scrollTo({ [LETTERS]: -900, dukung: 32, unduhan: 900 })
    expect(name()).toBe('Dukung madrasah')
    await scrollTo({ dukung: -900, unduhan: 700 })
    expect(name()).toBe('Dukung madrasah')
    await scrollTo({ unduhan: 32 })
    expect(name()).toBe('Unduhan')
    wrapper.unmount()
  })

  it('lists every part, marks the current one and goes to the chosen one', async () => {
    const { router, wrapper } = await openPageWith(services, '/services')
    await scrollTo({ header: -60, [LETTERS]: 10, dukung: 900, unduhan: 1800 })
    await wrapper.get('.pill-part').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    const items = page.findAll('[role="menuitem"]')
    expect(items.map((item) => item.text())).toEqual([
      'Surat',
      'Dukung madrasah',
      'Unduhan',
      'Kembali ke atas',
    ])
    expect(
      page.findAll('[aria-current="location"]').map((item) => item.text()),
    ).toEqual(['Surat'])
    await items[2]?.trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/services#unduhan')
    expect(page.find('[role="menu"]').exists()).toBe(false)
    await vi.waitFor(() =>
      expect(document.activeElement?.textContent).toBe('Unduhan'),
    )
    wrapper.unmount()
  })

  it('closes with Escape and goes back to the top from the last entry', async () => {
    const toTop = vi.spyOn(window, 'scrollTo').mockReturnValue(undefined)
    const { wrapper } = await openPageWith(services, '/services')
    await scrollTo({ header: -60 })
    const button = wrapper.get('.pill-part')
    await button.trigger('keydown', { key: 'Enter' })
    await flushPromises()
    await page.get('[role="menu"]').trigger('keydown', { key: 'Escape' })
    await flushPromises()
    expect(page.find('[role="menu"]').exists()).toBe(false)
    await vi.waitFor(() => expect(document.activeElement).toBe(button.element))
    await button.trigger('keydown', { key: 'Enter' })
    await flushPromises()
    await page.findAll('[role="menuitem"]').at(-1)?.trigger('click')
    await flushPromises()
    expect(toTop).toHaveBeenCalledWith({ top: 0 })
    await vi.waitFor(() =>
      expect(document.activeElement?.className).toContain('brand-link'),
    )
    wrapper.unmount()
  })

  it('gives the categories on a page of the explore room', async () => {
    const { router, wrapper } = await openPageWith(
      '<h1>Meja belajar</h1>',
      '/explore/learn',
    )
    await scrollTo({ header: -60 })
    expect(wrapper.get('.pill-name').text()).toBe('Meja belajar')
    await wrapper.get('.pill-part').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    const items = page.findAll('[role="menuitem"]')
    expect(items).toHaveLength(8)
    await items[2]?.trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/explore/games')
    wrapper.unmount()
  })

  it('shows the name of a page without parts as plain text', async () => {
    const { wrapper } = await openPageWith('<h1>Agenda</h1>', '/agenda')
    await scrollTo({ header: -60 })
    expect(wrapper.find('.pill-part').exists()).toBe(false)
    expect(wrapper.get('.pill-page').text()).toBe('Agenda')
    wrapper.unmount()
  })

  it('walks through the names in reading order with all four arrow keys', async () => {
    const { wrapper } = await openPageWith(services, '/services')
    await scrollTo({ header: -60 })
    await wrapper.get('.pill-part').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    const press = async (key: string) => {
      const target = page
        .findAll('[role="menuitem"]')
        .find((item) => item.element === document.activeElement)
      await (target ?? page.get('[role="menu"]')).trigger('keydown', { key })
      await flushPromises()
      return document.activeElement?.textContent?.trim()
    }
    await press('Home')
    expect(await press('ArrowRight')).toBe('Dukung madrasah')
    expect(await press('ArrowDown')).toBe('Unduhan')
    expect(await press('ArrowRight')).toBe('Kembali ke atas')
    expect(await press('ArrowLeft')).toBe('Unduhan')
    expect(await press('ArrowUp')).toBe('Dukung madrasah')
    wrapper.unmount()
  })

  it('reaches search and admission from its menu', async () => {
    const { wrapper } = await openPageWith('<h1>Agenda</h1>', '/agenda')
    await scrollTo({ header: -60 })
    const menuButton = buttonNamed(wrapper.get('.landing-pill'), 'Menu')
    ;(menuButton.element as HTMLElement).focus()
    await menuButton.trigger('click')
    await flushPromises()
    const menu = page.get('[role="dialog"]')
    expect(buttonNamed(menu, 'Daftar PPDB').attributes('href')).toContain(
      'admission',
    )
    expect(menu.find('[role="checkbox"]').exists()).toBe(false)
    await buttonNamed(menu, 'Cari').trigger('click')
    await flushPromises()
    await vi.waitFor(() =>
      expect(page.get('[role="dialog"] h2').text()).toContain('Cari di MTs'),
    )
    expect(page.findAll('[role="dialog"]')).toHaveLength(1)
    await page.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })
    await flushPromises()
    await vi.waitFor(() =>
      expect(document.activeElement?.getAttribute('aria-label')).toBe('Menu'),
    )
    wrapper.unmount()
  })
})
