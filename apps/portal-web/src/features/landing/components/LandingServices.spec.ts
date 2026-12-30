// @vitest-environment happy-dom
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import { prayerCalendarApi } from '@/shared/api/prayerCalendarApi'
import { mountWithQueries, SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import { agendaApi } from '@/features/agenda/api/agendaApi'
import { QUIZ_QUESTIONS } from '../data/quizQuestions'
import LandingAdmissionSection from './LandingAdmissionSection.vue'
import LandingAskForm from './LandingAskForm.vue'
import LandingCalendarSection from './LandingCalendarSection.vue'
import LandingFaqSection from './LandingFaqSection.vue'
import MemoryGame from './MemoryGame.vue'
import QuizGame from './QuizGame.vue'

const meta = { page: 1, limit: 20, total: 0 }
const holiday = {
  id: 'h',
  title: 'Libur semester',
  slug: 'libur-semester',
  description: '',
  location: 'Rumah',
  startTime: '2026-12-30T01:00:00Z',
  endTime: '2027-01-02T05:00:00Z',
  coverImageUrl: null,
  publishedAt: '2026-12-01T00:00:00Z',
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date', 'setTimeout', 'clearTimeout'] })
  vi.setSystemTime('2026-12-30T18:00:00Z')
  localStorage.clear()
})

afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('calendar', () => {
  const mountCalendar = () => mountWithQueries(LandingCalendarSection)

  beforeEach(() => {
    vi.spyOn(prayerCalendarApi, 'get').mockResolvedValue(SAMPLE_CALENDAR)
  })

  it('opens on today in school time and follows an event into the new year', async () => {
    vi.spyOn(agendaApi, 'listPublic').mockImplementation(({ scope }) =>
      Promise.resolve({ data: scope === 'upcoming' ? [holiday] : [], meta }),
    )
    const wrapper = mountCalendar()
    await flushPromises()

    expect(wrapper.get('.calendar-date').text()).toBe('Kamis, 31 Desember 2026')
    expect(wrapper.get('.calendar-events').text()).toContain('Libur semester')
    expect(wrapper.findAll('.calendar-day--event')).toHaveLength(2)

    await wrapper.get('[aria-label="Bulan berikutnya"]').trigger('click')
    expect(wrapper.get('.calendar-month').text()).toBe('Januari 2027')
    expect(wrapper.findAll('.calendar-day--event')).toHaveLength(2)
    await wrapper.findAll('.calendar-day')[2]?.trigger('click')
    expect(wrapper.get('.calendar-events').text()).toBe(
      'Tidak ada agenda di tanggal ini.',
    )
  })

  it('points to the full list when not every event is loaded', async () => {
    vi.spyOn(agendaApi, 'listPublic').mockResolvedValue({
      data: [],
      meta: { ...meta, total: 51 },
    })
    const wrapper = mountCalendar()
    await flushPromises()

    expect(wrapper.get('.calendar-events').text()).toContain(
      'belum semua agenda dimuat',
    )
    expect(wrapper.findComponent(RouterLinkStub).props('to')).toBe('/agenda')
  })

  it('never calls a day empty when the agenda did not load', async () => {
    const list = vi
      .spyOn(agendaApi, 'listPublic')
      .mockRejectedValue(new Error('down'))
    const wrapper = mountCalendar()
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain(
      'Agenda belum bisa dimuat',
    )
    expect(wrapper.text()).not.toContain('Tidak ada agenda')
    list.mockResolvedValue({ data: [holiday], meta: { ...meta, total: 1 } })
    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
  })
})

describe('admission', () => {
  it('remembers the ready documents and ignores unknown ones', async () => {
    localStorage.setItem('portal-admission-documents', 'photo,unknown')
    const wrapper = mount(LandingAdmissionSection)

    expect(wrapper.get('.checklist-count').text()).toBe('1 dari 5 berkas siap')
    for (const box of wrapper.findAll('[aria-checked="false"]')) {
      await box.trigger('click')
    }
    expect(wrapper.get('.checklist-count').text()).toContain(
      'Semua berkas siap',
    )
    const again = mount(LandingAdmissionSection)
    expect(again.get('.checklist-count').text()).toContain('Semua berkas siap')
  })

  it('still works when the browser keeps nothing', async () => {
    vi.stubGlobal('localStorage', {
      getItem() {
        throw new Error('blocked')
      },
      setItem() {
        throw new Error('blocked')
      },
    })
    const wrapper = mount(LandingAdmissionSection)

    await wrapper.get('[role="checkbox"]').trigger('click')
    expect(wrapper.get('.checklist-count').text()).toBe('1 dari 5 berkas siap')
  })
})

describe('questions', () => {
  it('answers from the profile and says when nothing is found', async () => {
    const wrapper = mount(LandingFaqSection, {
      props: { identity: null, serviceHours: '07.00', curriculumName: null },
    })

    await wrapper.get('input[type="search"]').setValue('07.00')
    expect(wrapper.findAll('[data-slot="accordion-item"]')).toHaveLength(1)
    await wrapper.get('input[type="search"]').setValue('tidak ada ini')
    expect(wrapper.get('.faq-empty').text()).toContain('"tidak ada ini"')
  })

  it('asks for the question before it opens another app', async () => {
    const wrapper = mount(LandingAskForm, {
      props: { phone: '081234567890', email: 'info@example.org' },
      attachTo: document.body,
    })
    const [whatsApp, email] = wrapper.findAll('a')

    const refused = new MouseEvent('click', { cancelable: true })
    whatsApp?.element.dispatchEvent(refused)
    await flushPromises()
    expect(refused.defaultPrevented).toBe(true)
    const label = wrapper.get('label[for="ask-message"]')
    expect(label.text()).toBe('Tulis dulu pertanyaannya.')
    expect(document.activeElement?.tagName).toBe('TEXTAREA')

    await wrapper.get('textarea').setValue('Kapan & di mana?')
    expect(label.text()).toBe('Pertanyaan')
    expect(whatsApp?.attributes('href')).toContain('Kapan%20%26%20di%20mana%3F')
    expect(email?.attributes('href')).toContain('mailto:info@example.org?')
    wrapper.unmount()
  })

  it('says so when the school has no address to send to', () => {
    const wrapper = mount(LandingAskForm, { props: { phone: '', email: null } })

    expect(wrapper.findAll('a')).toHaveLength(0)
    expect(wrapper.text()).toContain('belum bisa dikirim')
  })
})

describe('games', () => {
  it('counts the first answer only and shows the score at the end', async () => {
    const wrapper = mount(QuizGame)
    for (const [index, { answer, choices }] of QUIZ_QUESTIONS.entries()) {
      const wrong = choices.find((choice) => choice !== answer) ?? ''
      for (const text of index === 0 ? [wrong, answer] : [answer, answer]) {
        await buttonNamed(wrapper, text).trigger('click')
      }
      await wrapper.findAll('button').at(-1)?.trigger('click')
    }

    expect(wrapper.get('.quiz-score').text()).toBe('5 dari 6')
    await wrapper.get('button').trigger('click')
    expect(wrapper.text()).toContain('Pertanyaan 1 dari 6')
  })

  it('opens two cards at most and turns a wrong pair back', async () => {
    vi.spyOn(Math, 'random').mockReturnValue(0.999)
    const wrapper = mount(MemoryGame)
    const cards = wrapper.findAll('.memory-card')
    const open = () => wrapper.findAll('.memory-card--open').length

    for (const card of cards.slice(0, 3)) await card.trigger('click')
    expect(open()).toBe(2)
    await vi.advanceTimersByTimeAsync(900)
    expect(open()).toBe(0)
    for (const card of cards.slice(0, 6)) {
      const label = card.attributes('aria-label')
      await card.trigger('click')
      expect(card.attributes('aria-label')).not.toBe(label)
      const name = card.attributes('aria-label')?.split(', ')[1]
      for (const other of cards.slice(6)) {
        if (open() % 2 === 0) break
        await other.trigger('click')
        if (other.attributes('aria-label')?.split(', ')[1] === name) break
        await vi.advanceTimersByTimeAsync(900)
        await card.trigger('click')
      }
    }
    expect(wrapper.findAll('.memory-card--found')).toHaveLength(12)
    expect(wrapper.get('.game-state').text()).toContain('Selesai dalam')
  })
})
