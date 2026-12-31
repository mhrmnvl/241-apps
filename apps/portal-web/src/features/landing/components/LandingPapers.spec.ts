// @vitest-environment happy-dom
import {
  enableAutoUnmount,
  flushPromises,
  type VueWrapper,
} from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import { mountLoaded, mountWithQueries } from '@/test/prayerCalendar'
import { STORY_KINDS } from '@/features/story'
import { WORK_KINDS } from '@/features/work'
import { landingApi } from '../api/landingApi'
import type { StoryKind, WorkKind } from '../types'
import LandingStoriesSection from './LandingStoriesSection.vue'
import LandingWorksSection from './LandingWorksSection.vue'

type Totals<K extends string> = Partial<Record<K, number>>

const publishedAt = '2026-12-01T00:00:00Z'

function meta<K extends string>(
  kinds: readonly K[],
  totals: Totals<K>,
  kind: K,
  page: number,
) {
  const counts = kinds.map((item) => ({ kind: item, total: totals[item] ?? 0 }))
  return { total: totals[kind] ?? 0, page, limit: 1, counts }
}

function serveWorks(totals: Totals<WorkKind>, change = {}) {
  return vi.spyOn(landingApi, 'getWorks').mockImplementation((kind, page) =>
    Promise.resolve({
      data:
        page > (totals[kind] ?? 0)
          ? []
          : [
              {
                id: `${kind}-${page}`,
                kind,
                title: `${kind} ke-${page}`,
                body: `Isi ${page}`,
                imageUrl: null,
                studentName: 'Aisyah',
                className: 'VIII A',
                publishedAt,
                ...change,
              },
            ],
      meta: meta(WORK_KINDS, totals, kind, page),
    }),
  )
}

function serveStories(totals: Totals<StoryKind>) {
  return vi.spyOn(landingApi, 'getStories').mockImplementation((kind, page) =>
    Promise.resolve({
      data: [
        {
          id: `${kind}-${page}`,
          kind,
          body: `Cerita ${kind} ${page}`,
          name: 'Bu Rina',
          detail: 'Orang tua siswa kelas VII',
          publishedAt,
        },
      ],
      meta: meta(STORY_KINDS, totals, kind, page),
    }),
  )
}

function countOf(wrapper: VueWrapper) {
  return wrapper.get('[role="status"] .sr-only').text()
}

enableAutoUnmount(afterEach)

beforeEach(() => vi.restoreAllMocks())

describe('student works', () => {
  it('shows only kinds with content and starts at the newest', async () => {
    serveWorks({ DRAWING: 2, BOOK_REVIEW: 1 })
    const wrapper = await mountLoaded(LandingWorksSection)
    expect(wrapper.findAll('.work-note').map((note) => note.text())).toEqual([
      'Gambar',
      'Resensi',
    ])
    expect(wrapper.get('.work-title').text()).toBe('DRAWING ke-1')
    expect(wrapper.get('.work-author').text()).toBe('Aisyah, VIII A')
    expect(countOf(wrapper)).toBe('1 dari 2')
    expect(wrapper.text()).not.toContain('Contoh')
    await buttonNamed(wrapper, 'Resensi').trigger('click')
    await flushPromises()
    expect(wrapper.get('.work-title').text()).toBe('BOOK_REVIEW ke-1')
    expect(wrapper.find('.paper-turn').exists()).toBe(false)
  })

  it('goes round without an end and keeps the focus on the button', async () => {
    const serve = serveWorks({ POEM: 3 })
    const wrapper = await mountLoaded(LandingWorksSection)
    expect(serve.mock.calls).toEqual([
      ['POEM', 1],
      ['POEM', 2],
    ])
    document.body.append(wrapper.element)
    const before = buttonNamed(wrapper, 'Karya sebelumnya')
    const after = buttonNamed(wrapper, 'Karya berikutnya')

    wrapper.get<HTMLElement>('[aria-label="Karya sebelumnya"]').element.focus()
    await before.trigger('click')
    await flushPromises()
    expect(wrapper.get('.work-title').text()).toBe('POEM ke-3')
    expect(countOf(wrapper)).toBe('3 dari 3')
    expect(document.activeElement).toBe(before.element)
    for (const button of [before, after]) {
      expect(button.attributes('aria-disabled')).toBeUndefined()
      expect(button.attributes('disabled')).toBeUndefined()
    }

    await after.trigger('click')
    await flushPromises()
    expect(wrapper.get('.work-title').text()).toBe('POEM ke-1')
    expect(countOf(wrapper)).toBe('1 dari 3')
  })

  it('has the buttons inside the paper, outside the text that is read out', async () => {
    serveWorks({ POEM: 2 })
    const wrapper = await mountLoaded(LandingWorksSection)
    expect(wrapper.find('.work-paper .paper-turn').exists()).toBe(true)
    expect(wrapper.find('[role="status"] .paper-turn').exists()).toBe(false)
    expect(wrapper.get('.paper-turn').text()).toBe('')
  })

  it('never shows an older answer after fast clicks', async () => {
    const serve = serveWorks({ POEM: 4 })
    const answer = serve.getMockImplementation()
    const waiting = new Map<number, () => void>()
    serve.mockImplementation(async (kind, page) => {
      if (page > 1) {
        await new Promise<void>((resolve) => waiting.set(page, resolve))
      }
      if (!answer) throw new Error('no answer')
      return answer(kind, page)
    })
    const wrapper = await mountLoaded(LandingWorksSection)
    const after = buttonNamed(wrapper, 'Karya berikutnya')
    await after.trigger('click')
    await after.trigger('click')
    expect(wrapper.get('.work-title').text()).toBe('POEM ke-1')
    expect(countOf(wrapper)).toBe('1 dari 4')
    waiting.get(3)?.()
    await flushPromises()
    expect(wrapper.get('.work-title').text()).toBe('POEM ke-3')
    waiting.get(2)?.()
    await flushPromises()
    expect(wrapper.get('.work-title').text()).toBe('POEM ke-3')
    expect(countOf(wrapper)).toBe('3 dari 4')
  })

  it('starts at the first one again for another kind', async () => {
    serveWorks({ POEM: 3, DRAWING: 3 })
    const wrapper = await mountLoaded(LandingWorksSection)
    await buttonNamed(wrapper, 'Karya berikutnya').trigger('click')
    await buttonNamed(wrapper, 'Gambar').trigger('click')
    await flushPromises()
    expect(countOf(wrapper)).toBe('1 dari 3')
  })

  it('shows a picture with its text, and a text without any HTML', async () => {
    serveWorks(
      { DRAWING: 1 },
      {
        body: '<b>Satu</b>\nDua',
        imageUrl: '/portal/public/media/x',
        imageAltText: 'Masjid di sore hari',
      },
    )
    const wrapper = await mountLoaded(LandingWorksSection)
    const picture = wrapper.get('.work-picture')
    expect(picture.attributes('src')).toBe('/portal/public/media/x')
    expect(picture.attributes('alt')).toBe('Masjid di sore hari')
    expect(wrapper.get('.long-text').text()).toBe('<b>Satu</b>\nDua')
  })

  it('shows a picture alone', async () => {
    serveWorks({ DRAWING: 1 }, { body: null, imageUrl: '/x' })
    const wrapper = await mountLoaded(LandingWorksSection)
    expect(wrapper.find('.work-picture').exists()).toBe(true)
    expect(wrapper.find('.long-text').exists()).toBe(false)
  })

  it('opens and closes a long text, and closes it for the next one', async () => {
    serveWorks({ SHORT_STORY: 2 }, { body: 'kata '.repeat(1200) })
    const wrapper = await mountLoaded(LandingWorksSection)
    const length = () => wrapper.get('.long-text').text().length
    expect(length()).toBeLessThan(430)
    await buttonNamed(wrapper, 'Baca selengkapnya').trigger('click')
    expect(length()).toBeGreaterThan(5900)
    expect(buttonNamed(wrapper, 'Tutup lagi').attributes('aria-expanded')).toBe(
      'true',
    )
    await buttonNamed(wrapper, 'Karya berikutnya').trigger('click')
    expect(length()).toBeLessThan(430)
  })

  it('keeps the example while nothing is published', async () => {
    serveWorks({})
    const wrapper = await mountLoaded(LandingWorksSection)
    expect(wrapper.text()).toContain('Contoh')
    expect(wrapper.findAll('.work-note')).toHaveLength(6)
    await buttonNamed(wrapper, 'Resensi').trigger('click')
    expect(wrapper.get('.work-title').text()).toBe('Judul buku')
    expect(wrapper.find('.paper-turn').exists()).toBe(false)
  })

  it('says when the works did not come, and asks again', async () => {
    vi.spyOn(landingApi, 'getWorks').mockRejectedValue(new Error('down'))
    const wrapper = await mountLoaded(LandingWorksSection)
    expect(wrapper.get('[role="alert"]').text()).toContain('Bagian ini belum')
    expect(wrapper.text()).not.toContain('Contoh')
    serveWorks({ POEM: 1 })
    await wrapper.get('[role="alert"] button').trigger('click')
    await vi.waitFor(() =>
      expect(wrapper.get('.work-title').text()).toBe('POEM ke-1'),
    )
  })

  it('keeps the choices when only the next page fails', async () => {
    const serve = serveWorks({ POEM: 2 })
    const answer = serve.getMockImplementation()
    serve.mockImplementation((kind, page) =>
      page === 2 || !answer
        ? Promise.reject(new Error('down'))
        : answer(kind, page),
    )
    const wrapper = await mountLoaded(LandingWorksSection)
    await buttonNamed(wrapper, 'Karya berikutnya').trigger('click')
    await flushPromises()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    await buttonNamed(wrapper, 'Karya sebelumnya').trigger('click')
    await flushPromises()
    expect(wrapper.get('.work-title').text()).toBe('POEM ke-1')
  })

  it('reaches the new last page after a fresh answer grows the count', async () => {
    serveWorks({ DRAWING: 3 })
    const wrapper = await mountLoaded(LandingWorksSection)
    serveWorks({ DRAWING: 4 })
    const next = buttonNamed(wrapper, 'Karya berikutnya')
    await next.trigger('click')
    await flushPromises()
    await next.trigger('click')
    await vi.waitFor(() => expect(countOf(wrapper)).toBe('3 dari 4'))
    await next.trigger('click')
    await vi.waitFor(() => expect(countOf(wrapper)).toBe('4 dari 4'))
    await next.trigger('click')
    expect(countOf(wrapper)).toBe('1 dari 4')
  })

  it('does not replace current counts with a late answer for another kind', async () => {
    const old = serveWorks({ POEM: 3, DRAWING: 1 }).getMockImplementation()
    let release: (() => void) | undefined
    const waiting = new Promise<void>((resolve) => {
      release = resolve
    })
    const fresh = serveWorks({ POEM: 3, DRAWING: 2 })
    const answer = fresh.getMockImplementation()
    fresh.mockImplementation(async (kind, page) => {
      if (kind === 'POEM' && page === 2) {
        await waiting
        if (old) return old(kind, page)
      }
      if (!answer) throw new Error('The sample needs a page')
      return answer(kind, page)
    })
    const wrapper = await mountLoaded(LandingWorksSection)
    await buttonNamed(wrapper, 'Karya berikutnya').trigger('click')
    await buttonNamed(wrapper, 'Gambar').trigger('click')
    await vi.waitFor(() => expect(countOf(wrapper)).toBe('1 dari 2'))
    release?.()
    await flushPromises()
    await buttonNamed(wrapper, 'Karya berikutnya').trigger('click')
    await vi.waitFor(() => expect(countOf(wrapper)).toBe('2 dari 2'))
  })

  it('goes back to the last one when works were taken away', async () => {
    serveWorks({ POEM: 3 })
    const wrapper = await mountLoaded(LandingWorksSection)
    serveWorks({ POEM: 2 })
    await buttonNamed(wrapper, 'Karya berikutnya').trigger('click')
    await flushPromises()
    await buttonNamed(wrapper, 'Karya berikutnya').trigger('click')
    await flushPromises()
    await vi.waitFor(() => expect(countOf(wrapper)).toBe('2 dari 2'))
    expect(wrapper.get('.work-title').text()).toBe('POEM ke-2')
  })
})

describe('stories', () => {
  it('shows the voices that have a story, each with its own portrait', async () => {
    serveStories({ PARENT: 8 })
    const wrapper = await mountLoaded(LandingStoriesSection)
    expect(wrapper.findAll('.voice')).toHaveLength(1)
    expect(wrapper.get('.voice').classes()).toContain('voice--parent')
    expect(wrapper.get('.story').text()).toContain('Cerita PARENT 1')
    await buttonNamed(wrapper, 'Cerita berikutnya').trigger('click')
    expect(wrapper.get('.story').text()).toContain('Cerita PARENT 2')
    expect(countOf(wrapper)).toBe('2 dari 8')
  })

  it('keeps the example and the bodies of the school', async () => {
    serveStories({})
    const wrapper = await mountLoaded(LandingStoriesSection)
    expect(wrapper.text()).toContain('Contoh')
    await buttonNamed(wrapper, 'NAAlumni').trigger('click')
    expect(wrapper.get('.story-name').text()).toBe('Nama alumni')
  })

  it('does not call it an example before the answer is there', () => {
    vi.spyOn(landingApi, 'getStories').mockReturnValue(new Promise(vi.fn()))
    const wrapper = mountWithQueries(LandingStoriesSection)
    expect(wrapper.text()).toContain('Memuat cerita')
    expect(wrapper.get('.section-head').text()).not.toContain('Contoh')
  })
})
