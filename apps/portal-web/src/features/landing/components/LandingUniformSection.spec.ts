// @vitest-environment happy-dom
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import type { UniformDay } from '../types'
import LandingUniformSection from './LandingUniformSection.vue'

const DAYS: UniformDay[] = [
  { dayOfWeek: 1, outfit: 'WHITE_BROWN' },
  { dayOfWeek: 2, outfit: 'WHITE_BROWN' },
  { dayOfWeek: 4, outfit: 'LOGO_BATIK' },
  { dayOfWeek: 7, outfit: 'SPORTS' },
]

const WORN: Record<string, string> = {
  'Putih dan cokelat': 'Senin',
  Olahraga: 'Saat ada pelajaran olahraga',
  Jas: 'Oleh staf organisasi siswa, seperti OSIS di SMP',
}

function openWith(
  uniforms: UniformDay[] = [{ dayOfWeek: 1, outfit: 'WHITE_BROWN' }],
) {
  const wrapper = mount(LandingUniformSection, { props: { uniforms } })
  return {
    wrapper,
    chosen: () => wrapper.get('[aria-pressed="true"]').text(),
    answer: () => wrapper.get('.uniform-answer').text(),
    row: (label: string) =>
      wrapper
        .findAll('.uniform-details div')
        .find((line) => line.get('dt').text() === label)
        ?.get('dd')
        .text(),
    files: () =>
      wrapper.findAll('image').map((image) => image.attributes('href')),
  }
}

enableAutoUnmount(afterEach)
beforeEach(() => vi.useFakeTimers({ now: new Date('2026-12-30T18:00:00Z') }))
afterEach(() => vi.useRealTimers())

describe('uniforms', () => {
  it('shows six real outfits and says nothing about days it does not know', async () => {
    const { wrapper, chosen, answer, row } = openWith()
    expect(wrapper.findAll('button').map((tab) => tab.text())).toEqual([
      'Putih dan cokelat',
      'Biru dan emas',
      'Batik',
      'Pramuka',
      'Olahraga',
      'Jas',
    ])
    expect(chosen()).toBe('Putih dan cokelat')
    for (const tab of wrapper.findAll('.marker-tab')) {
      await tab.trigger('click')
      expect(answer()).toContain(tab.text())
      expect(row('Putra')).toBeTruthy()
      expect(row('Putri')).toBeTruthy()
      expect(row('Dipakai')).toBe(WORN[tab.text()])
    }
    expect(wrapper.text()).not.toContain('Contoh')
  })

  it('shows the scout uniform on its day', () => {
    const { chosen, answer, row } = openWith([
      { dayOfWeek: 4, outfit: 'SCOUT' },
    ])
    expect(chosen()).toBe('Pramuka')
    expect(row('Putra')).toBe('Seragam pramuka dan celana cokelat tua.')
    expect(row('Putri')).toBe(
      'Seragam pramuka, rok cokelat tua, dan kerudung cokelat pramuka.',
    )
    expect(answer()).toContain('Dipakai hari ini')
    expect(row('Dipakai')).toBe('Kamis')
  })

  it('gives the smallest size of the square headscarf only where it is worn', async () => {
    const { wrapper, row } = openWith()
    const withLength: string[] = []
    for (const tab of wrapper.findAll('.marker-tab')) {
      await tab.trigger('click')
      if (row('Kerudung')?.includes('minimal 130\u00a0×\u00a0130\u00a0cm.'))
        withLength.push(tab.text())
    }
    expect(withLength).toEqual([
      'Putih dan cokelat',
      'Biru dan emas',
      'Batik',
      'Pramuka',
    ])
  })

  it('gives the blue and the batik outfit a black headscarf', async () => {
    const { wrapper, row } = openWith()
    for (const name of ['Biru dan emas', 'Batik']) {
      await buttonNamed(wrapper, name).trigger('click')
      expect(row('Putri')).toContain('kerudung khoas hitam')
    }
  })

  it('names the boys and the girls of the student organisation apart', async () => {
    const { wrapper, row } = openWith()
    await buttonNamed(wrapper, 'Jas').trigger('click')
    expect(row('Putra')).toBe('Staf Rijalul Ghad.')
    expect(row('Putri')).toBe('Staf Ummahatul Ghad.')
  })

  it('asks only for the drawing of the chosen outfit', async () => {
    const { wrapper, files } = openWith()
    expect(files()).toHaveLength(1)
    const [first] = files()
    await buttonNamed(wrapper, 'Jas').trigger('click')
    expect(files()).toHaveLength(1)
    expect(files()).not.toEqual([first])
    expect(wrapper.get('[role="img"]').attributes('aria-label')).toBe(
      'Seragam Jas',
    )
  })

  it('opens on the outfit of today in school time and names the days', async () => {
    const { wrapper, chosen, answer, row } = openWith(DAYS)
    expect(chosen()).toBe('Batik')
    expect(answer()).toContain('Dipakai hari ini')
    expect(row('Dipakai')).toBe('Kamis')
    await buttonNamed(wrapper, 'Putih dan cokelat').trigger('click')
    expect(row('Dipakai')).toBe('Senin dan Selasa')
    expect(answer()).not.toContain('hari ini')
  })

  it('knows Sunday and opens on the first outfit on a free day', () => {
    vi.setSystemTime('2027-01-03T05:00:00Z')
    expect(openWith(DAYS).chosen()).toBe('Olahraga')
    vi.setSystemTime('2027-01-02T05:00:00Z')
    const free = openWith(DAYS)
    expect(free.chosen()).toBe('Putih dan cokelat')
    expect(free.answer()).not.toContain('hari ini')
  })

  it('updates today at Jakarta midnight without replacing a manual choice', async () => {
    vi.setSystemTime('2027-01-03T16:59:59Z')
    const { wrapper, chosen, answer } = openWith(DAYS)
    expect(chosen()).toBe('Olahraga')
    await buttonNamed(wrapper, 'Putih dan cokelat').trigger('click')
    expect(answer()).not.toContain('hari ini')
    await vi.advanceTimersByTimeAsync(1000)
    expect(chosen()).toBe('Putih dan cokelat')
    expect(answer()).toContain('Dipakai hari ini')
  })

  it('leaves out an outfit that it does not know', () => {
    const { chosen, answer } = openWith(
      JSON.parse('[{"dayOfWeek":4,"outfit":"RAINCOAT"}]'),
    )
    expect(chosen()).toBe('Putih dan cokelat')
    expect(answer()).not.toContain('Dipakai')
  })
})
