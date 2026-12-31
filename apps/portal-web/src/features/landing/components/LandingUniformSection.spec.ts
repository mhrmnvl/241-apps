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

function openWith(
  uniforms: UniformDay[] = [{ dayOfWeek: 1, outfit: 'WHITE_BROWN' }],
) {
  const wrapper = mount(LandingUniformSection, { props: { uniforms } })
  return {
    wrapper,
    chosen: () => wrapper.get('[aria-pressed="true"]').text(),
    answer: () => wrapper.get('.uniform-answer').text(),
    days: () =>
      wrapper
        .findAll('.uniform-text')
        .map((line) => line.text())
        .filter((line) => /^Dipakai (?!staf)/.test(line)),
    files: () =>
      wrapper.findAll('image').map((image) => image.attributes('href')),
  }
}

enableAutoUnmount(afterEach)
beforeEach(() => vi.useFakeTimers({ now: new Date('2026-12-30T18:00:00Z') }))
afterEach(() => vi.useRealTimers())

describe('uniforms', () => {
  it('shows six real outfits and says nothing about days it does not know', async () => {
    const { wrapper, chosen, answer, days } = openWith()
    expect(wrapper.findAll('button').map((tab) => tab.text())).toEqual([
      'Putih dan cokelat',
      'Biru dan emas',
      'Batik logo',
      'Pramuka',
      'Olahraga',
      'Jas',
    ])
    expect(chosen()).toBe('Putih dan cokelat')
    for (const tab of wrapper.findAll('.marker-tab')) {
      await tab.trigger('click')
      expect(answer()).toContain(tab.text())
      expect(days()).toEqual(
        tab.text() === 'Putih dan cokelat' ? ['Dipakai Senin'] : [],
      )
    }
    expect(wrapper.text()).not.toContain('Contoh')
  })

  it('shows the scout uniform on its day', () => {
    const { chosen, answer, days } = openWith([
      { dayOfWeek: 4, outfit: 'SCOUT' },
    ])
    expect(chosen()).toBe('Pramuka')
    expect(answer()).toContain(
      'Putra: seragam pramuka dan celana cokelat tua. Putri: seragam pramuka, rok cokelat tua, dan kerudung cokelat pramuka.',
    )
    expect(days()).toEqual(['Dipakai hari ini', 'Dipakai Kamis'])
  })

  it('gives the smallest size of the square headscarf only where it is worn', async () => {
    const { wrapper, answer } = openWith()
    const withLength: string[] = []
    for (const tab of wrapper.findAll('.marker-tab')) {
      await tab.trigger('click')
      if (
        answer().includes(
          'Kerudung putri segi empat, minimal 130\u00a0×\u00a0130\u00a0cm.',
        )
      )
        withLength.push(tab.text())
    }
    expect(withLength).toEqual([
      'Putih dan cokelat',
      'Biru dan emas',
      'Batik logo',
      'Pramuka',
    ])
  })

  it('says that the sports outfit goes with the lesson, not with a day', async () => {
    const { wrapper, answer, days } = openWith()
    await buttonNamed(wrapper, 'Olahraga').trigger('click')
    expect(answer()).toContain('Dipakai saat ada pelajaran olahraga.')
    expect(days()).toEqual([])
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
    const { wrapper, chosen, answer, days } = openWith(DAYS)
    expect(chosen()).toBe('Batik logo')
    expect(answer()).toContain('Dipakai hari ini')
    expect(answer()).toContain('Dipakai Kamis')
    await buttonNamed(wrapper, 'Putih dan cokelat').trigger('click')
    expect(answer()).toContain('Dipakai Senin dan Selasa')
    expect(answer()).not.toContain('hari ini')
    await buttonNamed(wrapper, 'Jas').trigger('click')
    expect(days()).toEqual([])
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
