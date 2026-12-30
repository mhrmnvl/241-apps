// @vitest-environment happy-dom
import { DOMWrapper, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import { createMemoryHistory, createRouter } from 'vue-router'
import HiddenLantern from './HiddenLantern.vue'
import LandingComfortPanel from './LandingComfortPanel.vue'
import LandingHeader from './LandingHeader.vue'
import LandingJourneySection from './LandingJourneySection.vue'
import LandingSchoolTypeSection from './LandingSchoolTypeSection.vue'
import LandingLettersSection from './LandingLettersSection.vue'
import LandingSafetySection from './LandingSafetySection.vue'
import LandingStructureSection from './LandingStructureSection.vue'
import LandingTimetableSection from './LandingTimetableSection.vue'
import LandingUniformSection from './LandingUniformSection.vue'
import LandingVisitSection from './LandingVisitSection.vue'
import LanternNotice from './LanternNotice.vue'

const page = new DOMWrapper(document.body)

beforeEach(() => {
  localStorage.clear()
  vi.useFakeTimers()
  vi.setSystemTime(new Date('2026-12-28T01:00:00Z'))
})

afterEach(() => {
  vi.useRealTimers()
})

describe('school sections', () => {
  it('marks the running lesson and moves on with the clock', async () => {
    const wrapper = mount(LandingTimetableSection)
    expect(wrapper.get('[aria-current="time"]').text()).toContain('Matematika')
    await vi.advanceTimersByTimeAsync(60 * 60_000)
    expect(wrapper.get('[aria-current="time"]').text()).toContain(
      'Bahasa Indonesia',
    )
    await wrapper.findAll('button')[1]?.trigger('click')
    expect(wrapper.find('[aria-current="time"]').exists()).toBe(false)
  })

  it('opens Monday when there is no school', () => {
    vi.setSystemTime(new Date('2026-12-27T01:00:00Z'))
    const wrapper = mount(LandingTimetableSection)
    expect(wrapper.get('[aria-pressed="true"]').text()).toBe('Senin')
    expect(wrapper.find('[aria-current="time"]').exists()).toBe(false)
  })

  it('shows who handles a need', async () => {
    const wrapper = mount(LandingStructureSection)
    await buttonNamed(wrapper, 'Surat dan ijazah').trigger('click')
    expect(wrapper.get('.structure-role[aria-pressed="true"]').text()).toBe(
      'Tata usaha',
    )
  })

  it('points the arrow only at the role it can reach', async () => {
    const wrapper = mount(LandingStructureSection)
    expect(wrapper.find('.structure-arrow').exists()).toBe(true)
    await buttonNamed(wrapper, 'Pembayaran').trigger('click')
    expect(wrapper.find('.structure-arrow').exists()).toBe(false)
  })

  it('names the colors only when the uniform has two', async () => {
    const wrapper = mount(LandingUniformSection)
    const notes = () => wrapper.findAll('text').map((note) => note.text())
    expect(notes()).toEqual(['Putih', 'biru tua'])
    await buttonNamed(wrapper, 'Rabu').trigger('click')
    expect(notes()).toEqual([])
  })

  it('tells the entry year for each grade', async () => {
    const wrapper = mount(LandingSchoolTypeSection)
    expect(wrapper.get('[role="status"]').text()).toContain('2027/2028')
    await wrapper.get('[aria-label="Kelas 4 SD atau MI"]').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toContain('2029/2030')
  })

  it('walks through the journey and starts over', async () => {
    const wrapper = mount(LandingJourneySection)
    const next = buttonNamed(wrapper, 'Lanjut')
    for (let step = 0; step < 4; step += 1) await next.trigger('click')
    expect(next.text()).toBe('Ulangi dari awal')
    await next.trigger('click')
    expect(wrapper.get('[aria-current="step"]').text()).toBe('Tahun berdiri')
  })

  it('gives the helpline number whoever asks', async () => {
    const wrapper = mount(LandingSafetySection)
    const first = wrapper.get('.safety-steps').text()
    await buttonNamed(wrapper, 'Saya orang tua').trigger('click')
    expect(wrapper.get('.safety-steps').text()).not.toBe(first)
    expect(wrapper.find('a[href="tel:129"]').exists()).toBe(true)
  })
})

describe('letters', () => {
  it('names what is still missing and forgets it for another letter', async () => {
    const wrapper = mount(LandingLettersSection, {
      props: { phone: '081200000000', email: null },
    })
    const message = () =>
      decodeURIComponent(wrapper.get('a').attributes('href') ?? '')
    await wrapper.findAll('[role="checkbox"]')[0]?.trigger('click')
    expect(message()).toContain('Yang belum siap: Keperluan suratnya.')
    await wrapper.findAll('[role="checkbox"]')[1]?.trigger('click')
    expect(message()).toContain('Semua syaratnya sudah siap.')
    await buttonNamed(wrapper, 'Izin tidak masuk').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toBe('2 syarat lagi.')
  })
})

describe('visit', () => {
  it('writes the chosen time into the message', async () => {
    const wrapper = mount(LandingVisitSection, {
      props: { phone: '0812 0000 0000', email: null },
    })
    await wrapper.get('[aria-label="Selasa, 5 Januari 2027"]').trigger('click')
    await buttonNamed(wrapper, '09.30').trigger('click')
    const people = wrapper.get('[role="slider"]')
    await people.trigger('keydown', { key: 'Home' })
    for (let more = 0; more < 4; more += 1) {
      await people.trigger('keydown', { key: 'ArrowRight' })
    }
    const link = wrapper.get('.visit-ticket a').attributes('href') ?? ''
    expect(link).toContain('https://wa.me/6281200000000?text=')
    expect(decodeURIComponent(link)).toContain(
      'Kami ingin datang Selasa, 5 Januari 2027 pukul 09.30, 5 orang.',
    )
    expect(wrapper.find('[aria-label^="Minggu"]').exists()).toBe(false)
  })

  it('says so when the school has no way to be reached yet', () => {
    const wrapper = mount(LandingVisitSection, {
      props: { phone: null, email: null },
    })
    expect(wrapper.find('.visit-ticket a').exists()).toBe(false)
    expect(wrapper.get('.visit-ticket').text()).toContain('belum bisa dikirim')
  })
})

describe('lanterns', () => {
  it('counts each lantern once and keeps it for the next visit', async () => {
    const notice = mount(LanternNotice)
    const lantern = mount(HiddenLantern, { props: { id: 'day' } })
    await lantern.trigger('click')
    await lantern.trigger('click')
    expect(notice.text()).toBe('Lentera 1 dari 5 ketemu.')
    expect(localStorage.getItem('portal-lanterns')).toBe('day')
    await vi.advanceTimersByTimeAsync(4000)
    expect(notice.text()).toBe('')
  })
})

describe('reading comfort', () => {
  it('applies the choices, keeps them and cleans up when it leaves', async () => {
    const root = document.documentElement
    const wrapper = mount(LandingComfortPanel, { attachTo: document.body })
    await buttonNamed(wrapper, 'Kenyamanan membaca').trigger('click')
    await flushPromises()
    const boxes = page.findAll('[role="checkbox"]')
    await boxes[0]?.trigger('click')
    await boxes[2]?.trigger('click')
    expect(root.dataset.comfort).toBe('large contrast')
    wrapper.unmount()
    expect(root.dataset.comfort).toBeUndefined()
    mount(LandingComfortPanel)
    expect(root.dataset.comfort).toBe('large contrast')
  })

  it('closes with Escape', async () => {
    const wrapper = mount(LandingComfortPanel, { attachTo: document.body })
    await buttonNamed(wrapper, 'Kenyamanan membaca').trigger('click')
    await flushPromises()
    expect(page.find('[role="checkbox"]').exists()).toBe(true)
    await page.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })
    await flushPromises()
    expect(page.find('[role="checkbox"]').exists()).toBe(false)
    wrapper.unmount()
  })
})

describe('header', () => {
  it('marks only the open page as active', async () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/',
          component: { template: '<i />' },
          children: [
            { path: 'news', component: { template: '<i />' } },
            { path: 'about', component: { template: '<i />' } },
          ],
        },
      ],
    })
    await router.push('/news')
    const wrapper = mount(LandingHeader, {
      props: { navItems: [], profile: null },
      global: { plugins: [router] },
    })
    const active = () =>
      wrapper.findAll('.desktop-nav-link--active').map((link) => link.text())
    expect(active()).toEqual(['Berita'])
    await router.push('/about')
    expect(active()).toEqual(['Profil'])
    await router.push('/')
    expect(active()).toEqual([])
  })
})
