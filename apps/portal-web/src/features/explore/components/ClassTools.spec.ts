// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import { nextTick } from 'vue'
import BranchingStory from './BranchingStory.vue'
import ClassPlant from './ClassPlant.vue'
import FlashcardDeck from './FlashcardDeck.vue'
import MorseSender from './MorseSender.vue'
import ReactionTest from './ReactionTest.vue'
import ScoreBoard from './ScoreBoard.vue'

beforeEach(() => {
  localStorage.clear()
  vi.useFakeTimers()
  vi.setSystemTime(new Date('2026-12-28T03:00:00Z'))
})

afterEach(() => {
  vi.useRealTimers()
})

describe('class tools', () => {
  it('waters the plant once a day and starts over after the flower', async () => {
    for (let day = 0; day < 7; day += 1) {
      vi.setSystemTime(new Date(Date.UTC(2026, 11, 20 + day, 3)))
      const wrapper = mount(ClassPlant)
      await wrapper.get('button').trigger('click')
      expect(wrapper.findAll('.plant-leaf')).toHaveLength(day + 1)
      expect(wrapper.emitted('done')?.length ?? 0).toBe(day === 2 ? 1 : 0)
      if (day < 6) {
        expect(wrapper.get('button').attributes('disabled')).toBeDefined()
      }
    }
    const grown = mount(ClassPlant)
    expect(grown.find('.plant-heart').exists()).toBe(true)
    await grown.get('button').trigger('click')
    expect(mount(ClassPlant).findAll('.plant-leaf')).toHaveLength(0)
  })

  it('asks a card again until it is known and keeps the deck', async () => {
    const wrapper = mount(FlashcardDeck)
    for (const word of ['satu', 'dua', 'tiga']) {
      const [front, back] = wrapper.findAll('input')
      await front?.setValue(word)
      await back?.setValue(`arti ${word}`)
      await wrapper.get('form').trigger('submit')
    }
    await buttonNamed(wrapper, 'Latihan 3 kartu').trigger('click')
    await wrapper.get('.flash').trigger('click')
    expect(wrapper.get('.flash').text()).toBe('arti satu')
    await buttonNamed(wrapper, 'Ulang nanti').trigger('click')
    expect(wrapper.get('.flash').text()).toBe('dua')
    await buttonNamed(wrapper, 'Sudah hafal').trigger('click')
    await buttonNamed(wrapper, 'Sudah hafal').trigger('click')
    expect(wrapper.get('.flash').text()).toBe('satu')
    expect(wrapper.emitted('done')).toBeUndefined()
    await buttonNamed(wrapper, 'Sudah hafal').trigger('click')
    expect(wrapper.emitted('done')).toHaveLength(1)
    expect(mount(FlashcardDeck).findAll('li')).toHaveLength(3)
  })

  it('stops sending when the message changes or the page is left', async () => {
    const wrapper = mount(MorseSender)
    await wrapper.get('button').trigger('click')
    expect(wrapper.find('.morse-lamp--lit').exists()).toBe(true)
    await wrapper.get('input').setValue('E')
    expect(wrapper.find('.morse-lamp--lit').exists()).toBe(false)
    expect(vi.getTimerCount()).toBe(0)
    await wrapper.get('button').trigger('click')
    vi.advanceTimersByTime(200)
    await nextTick()
    expect(wrapper.emitted('done')).toHaveLength(1)
    await wrapper.get('button').trigger('click')
    wrapper.unmount()
    expect(vi.getTimerCount()).toBe(0)
  })

  it('does not count a press before the color changes', async () => {
    const wrapper = mount(ReactionTest)
    const box = wrapper.get('.reaction')
    await box.trigger('click')
    await box.trigger('click')
    expect(box.text()).toContain('Terlalu cepat')
    expect(vi.getTimerCount()).toBe(0)
    await box.trigger('click')
    vi.advanceTimersByTime(4000)
    await nextTick()
    expect(box.text()).toBe('Sekarang!')
    await box.trigger('click')
    expect(wrapper.get('.tool-note').text()).toContain('dari 1 kali')
  })

  it('never shows a score below zero', async () => {
    const wrapper = mount(ScoreBoard)
    const [first] = wrapper.findAll('.score-points')
    await first?.trigger('click')
    const less = buttonNamed(wrapper, 'Kurangi satu dari Tim biru')
    await less.trigger('click')
    expect(first?.text()).toBe('0')
    expect(less.attributes('disabled')).toBeDefined()
  })

  it('counts the same ending of the story once', async () => {
    const wrapper = mount(BranchingStory)
    const press = async (label: string) =>
      wrapper
        .findAll('button')
        .find((button) => button.text() === label)
        ?.trigger('click')
    for (const last of ['Cari pemiliknya', 'Cari pemiliknya']) {
      await press('Ambil dan buka')
      await press(last)
      await press('Baca dari awal')
    }
    expect(wrapper.get('.tool-note').text()).toContain('1 dari 5')
    await press('Ambil dan buka')
    await press('Serahkan ke guru piket')
    expect(wrapper.emitted('done')).toHaveLength(1)
  })
})
