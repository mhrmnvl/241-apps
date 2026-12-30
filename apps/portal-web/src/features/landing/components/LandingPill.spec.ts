// @vitest-environment happy-dom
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
    { attachTo: document.body, global: { plugins: [router] } },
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
  <section id="surat"><h2>Mau mengurus surat apa?</h2></section>
  <section id="dukung"><h2>Ikut membesarkan madrasah</h2></section>
  <section id="unduhan"><h2>Berkas untuk dibawa pulang</h2></section>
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
    expect(name()).toBe('Ikut membantu')
    await scrollTo({ dukung: -900, unduhan: 700 })
    expect(name()).toBe('Ikut membantu')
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
      'Ikut membantu',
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
      expect(document.activeElement?.textContent).toBe(
        'Berkas untuk dibawa pulang',
      ),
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

  it('shows the name of a page without parts as plain text', async () => {
    const { wrapper } = await openPageWith('<h1>Agenda</h1>', '/agenda')
    await scrollTo({ header: -60 })
    expect(wrapper.find('.pill-part').exists()).toBe(false)
    expect(wrapper.get('.pill-page').text()).toBe('Agenda')
    wrapper.unmount()
  })

  it('keeps reading the part on the screen after its menu closes', async () => {
    const speak = vi.fn<(speech: { text: string }) => void>()
    const cancel = vi.fn()
    vi.stubGlobal('speechSynthesis', {
      getVoices: () => [{ lang: 'id-ID' }],
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      speak,
      cancel,
    })
    vi.stubGlobal(
      'SpeechSynthesisUtterance',
      class {
        constructor(readonly text: string) {}
      },
    )
    const { wrapper } = await openPageWith(services, '/services')
    await scrollTo({
      header: -60,
      [LETTERS]: -900,
      dukung: window.innerHeight / 2 - 10,
      unduhan: 1800,
    })
    const openMenu = async () => {
      await buttonNamed(wrapper.get('.landing-pill'), 'Menu').trigger('click')
      await flushPromises()
      return page.get('[role="dialog"]')
    }
    await buttonNamed(await openMenu(), 'Bacakan bagian ini').trigger('click')
    await flushPromises()
    expect(page.find('[role="dialog"]').exists()).toBe(false)
    expect(speak).toHaveBeenCalledTimes(1)
    expect(speak.mock.calls[0]?.[0].text).toContain('Ikut membesarkan madrasah')
    const stops = cancel.mock.calls.length
    await buttonNamed(await openMenu(), 'Berhenti membaca').trigger('click')
    expect(cancel).toHaveBeenCalledTimes(stops + 1)
    expect(
      buttonNamed(page.get('[role="dialog"]'), 'Bacakan bagian ini').exists(),
    ).toBe(true)
    wrapper.unmount()
    vi.unstubAllGlobals()
  })

  it('reaches search, comfort and admission from its menu', async () => {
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
    await menu.findAll('[role="checkbox"]')[2]?.trigger('click')
    expect(document.documentElement.dataset.comfort).toBe('contrast')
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
    localStorage.clear()
  })
})
