// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import PageCard from './PageCard.vue'

describe('PageCard', () => {
  it('shows the title, the actions and the content in one card', () => {
    const wrapper = mount(PageCard, {
      props: { title: 'Kelola Pengguna' },
      slots: { actions: '<button>Tambah</button>', default: '<p>Isi</p>' },
    })
    const header = wrapper.get('[data-slot="card-header"]')
    expect(header.get('[data-slot="card-title"]').text()).toBe(
      'Kelola Pengguna',
    )
    expect(header.findAll('button').map((item) => item.text())).toEqual([
      'Tambah',
    ])
    expect(wrapper.get('[data-slot="card-content"]').text()).toBe('Isi')
  })

  it('offers a named way back only when the page has one', async () => {
    const wrapper = mount(PageCard, { props: { title: 'Ubah Role' } })
    expect(wrapper.find('button').exists()).toBe(false)

    await wrapper.setProps({ backLabel: 'Kembali ke daftar role' })
    await wrapper
      .get('button[aria-label="Kembali ke daftar role"]')
      .trigger('click')
    expect(wrapper.emitted('back')).toHaveLength(1)
  })

  it('scrolls the content without squeezing the cards inside it', () => {
    const content = mount(PageCard, { props: { title: 'Dasbor' } })
      .get('[data-slot="card-content"]')
      .classes()
    expect(content).toEqual(
      expect.arrayContaining(['p-4', 'min-h-0', 'flex-1', 'overflow-auto']),
    )
    expect(content).not.toContain('flex')
  })

  it('closes with a thin footer until the page has footer actions', () => {
    const footer = (slots: Record<string, string>) =>
      mount(PageCard, { props: { title: 'Ubah Role' }, slots }).get(
        '[data-slot="card-footer"]',
      )
    expect(footer({}).attributes('data-plain')).toBe('true')

    const withActions = footer({ footer: '<button>Simpan</button>' })
    expect(withActions.attributes('data-plain')).toBeUndefined()
    expect(withActions.text()).toBe('Simpan')
  })

  it('names the record under the title and keeps its badge beside it', async () => {
    const wrapper = mount(PageCard, {
      props: { title: 'Ahmad Fauzi' },
      slots: { badge: '<span>Diterima</span>' },
    })
    const header = wrapper.get('[data-slot="card-header"]')
    expect(header.text()).toBe('Ahmad FauziDiterima')

    await wrapper.setProps({ subtitle: 'PSB-2026-0001' })
    expect(header.get('p').text()).toBe('PSB-2026-0001')
  })

  it('leaves its header and footer off the printed page', () => {
    for (const slots of [{}, { footer: '<button>Simpan</button>' }]) {
      const wrapper = mount(PageCard, { props: { title: 'Laporan' }, slots })
      for (const slot of ['card-header', 'card-footer']) {
        expect(wrapper.get(`[data-slot="${slot}"]`).classes(), slot).toContain(
          'print:hidden',
        )
      }
      expect(wrapper.get('[data-slot="card-content"]').classes()).not.toContain(
        'print:hidden',
      )
    }
  })
})
