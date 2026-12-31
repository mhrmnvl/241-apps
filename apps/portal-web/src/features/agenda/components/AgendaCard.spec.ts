// @vitest-environment happy-dom
import { mount, RouterLinkStub } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import AgendaCard from './AgendaCard.vue'

function cardFor(startTime: string, endTime = '2027-01-06T00:00:00Z') {
  return mount(AgendaCard, {
    props: {
      entry: {
        id: 'a',
        title: 'Rapat wali',
        slug: 'rapat-wali',
        description: '',
        location: 'Aula',
        startTime,
        endTime,
        coverImageUrl: null,
        publishedAt: '2026-12-01T00:00:00Z',
      },
    },
    global: { stubs: { RouterLink: RouterLinkStub } },
  }).text()
}

describe('AgendaCard', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date('2026-12-28T03:00:00Z'))
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('says how long the wait is in school time', () => {
    expect(cardFor('2027-01-05T01:00:00Z')).toContain('8 hari lagi')
    expect(cardFor('2026-12-28T17:30:00Z')).toContain('Besok')
    expect(cardFor('2026-12-28T08:00:00Z')).toContain('Hari ini')
  })

  it('knows an event that is still going on and one that is over', () => {
    const running = cardFor('2026-12-27T01:00:00Z', '2026-12-30T01:00:00Z')
    expect(running).toContain('Sedang berlangsung')
    const past = cardFor('2026-12-20T01:00:00Z', '2026-12-20T03:00:00Z')
    expect(past).not.toMatch(/lagi|Hari ini|Besok|berlangsung/)
  })

  it('shows the school day on its date leaf', () => {
    const late = cardFor('2026-12-31T17:30:00Z')
    expect(late).toMatch(/^1\s*Jan/)
  })
})
