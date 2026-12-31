// @vitest-environment happy-dom
import { enableAutoUnmount, mount, RouterLinkStub } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { mountLoaded } from '@/test/prayerCalendar'
import { EMPTY_ADMISSION, SAMPLE_ADMISSION } from '@/test/servedParts'
import { landingApi } from '../api/landingApi'
import { EXAMPLE_VISIT } from '@/features/school-profile/utils/profileExamples'
import LandingAdmissionSection from './LandingAdmissionSection.vue'
import LandingCtaSection from './LandingCtaSection.vue'
import LandingSchoolTypeSection from './LandingSchoolTypeSection.vue'
import LandingVisitSection from './LandingVisitSection.vue'

const CONTACT = { phone: null, email: 'info@example.sch.id' }

enableAutoUnmount(afterEach)
beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] })
  vi.setSystemTime(new Date('2026-12-31T03:00:00Z'))
  localStorage.clear()
})
afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
})

describe('the road to the entry year', () => {
  it('shows every year on the road and reads out only the entry year', async () => {
    const wrapper = mount(LandingSchoolTypeSection)
    const years = () =>
      wrapper.findAll('ol.entry-road > li strong').map((year) => year.text())
    expect(years()).toEqual([
      '2026/2027',
      '2027/2028',
      '2028/2029',
      '2029/2030',
      '2030',
    ])
    expect(wrapper.find('.entry-stop--later').exists()).toBe(false)
    await wrapper.get('[aria-label="Kelas 1 SD atau MI"]').trigger('click')
    expect(years()).toEqual([
      '2026/2027',
      '2032/2033',
      '2033/2034',
      '2034/2035',
      '2035',
    ])
    expect(wrapper.findAll('[role="status"]')).toHaveLength(1)
    const status = wrapper.get('[role="status"]').text()
    expect(status).toContain('2032/2033')
    expect(status).not.toMatch(/2026|2033\/2034/)
    expect(wrapper.findAll('.entry-stop--later')).toHaveLength(1)
  })

  it('advances the entry year at midnight in Jakarta without changing grade', async () => {
    vi.useFakeTimers()
    vi.setSystemTime('2027-06-30T16:59:59Z')
    const wrapper = mount(LandingSchoolTypeSection)
    const entry = () => wrapper.get('[role="status"]').text()
    expect(entry()).toContain('2027/2028')
    await vi.advanceTimersByTimeAsync(1000)
    expect(entry()).toContain('2028/2029')
  })
})

describe('the steps and cards of the admission', () => {
  async function open(steps: number, documents: number) {
    vi.spyOn(landingApi, 'getAdmission').mockResolvedValue({
      ...EMPTY_ADMISSION,
      waves: SAMPLE_ADMISSION.waves,
      steps: Array.from({ length: steps }, (_, place) => ({
        title: `Langkah ${place + 1}`,
        description: 'Dari rumah.',
      })),
      documents: Array.from({ length: documents }, (_, place) => ({
        name: `Berkas ${place + 1}`,
        requirement: 'REQUIRED' as const,
      })),
    })
    return mountLoaded(LandingAdmissionSection)
  }

  it.each([
    [1, '1', [0]],
    [5, '5', [4]],
    [6, '3', [2, 5]],
    [7, '4', [3, 6]],
    [10, '5', [4, 9]],
  ])(
    '%i steps: the road stops at the end of each row',
    async (count, columns, rowEnds) => {
      const wrapper = await open(count, 2)
      const steps = wrapper.findAll('.admission-step')
      expect(steps).toHaveLength(count)
      expect(wrapper.get('.admission-steps').attributes('style')).toContain(
        `--step-columns: ${columns}`,
      )
      expect(
        steps.flatMap((step, place) =>
          step.classes('admission-step--joined') ? [] : [place],
        ),
      ).toEqual(rowEnds)
    },
  )

  it('shows no list without steps', async () => {
    const wrapper = await open(0, 2)
    expect(wrapper.find('.admission-steps').exists()).toBe(false)
    expect(wrapper.findAll('.admission-card')).toHaveLength(2)
  })

  it('gives the whole width to the first card without documents', async () => {
    const wrapper = await open(5, 0)
    expect(wrapper.findAll('.admission-card')).toHaveLength(1)
    expect(wrapper.find('.admission-cards--single').exists()).toBe(true)
  })

  it('lists all fifteen documents beside the first card', async () => {
    const wrapper = await open(5, 15)
    expect(wrapper.findAll('.admission-documents label')).toHaveLength(15)
    expect(wrapper.find('.admission-cards--single').exists()).toBe(false)
  })
})

describe('the visit', () => {
  it('invites with drawings only while no visiting times are known', () => {
    const wrapper = mount(LandingVisitSection, { props: CONTACT })
    expect(wrapper.get('h3').text()).toBe('Datang dan lihat langsung')
    expect(wrapper.text()).toContain('Kirim pesan dulu')
    const drawings = wrapper.findAll('.visit-ticket img')
    expect(drawings).toHaveLength(4)
    expect(drawings.every((img) => img.attributes('alt') === '')).toBe(true)
  })

  it('keeps the choices when the visiting times are known', () => {
    const wrapper = mount(LandingVisitSection, {
      props: { ...CONTACT, visit: EXAMPLE_VISIT },
    })
    expect(wrapper.find('.visit-choices').exists()).toBe(true)
    expect(wrapper.find('.visit-ticket img').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Kirim pesan dulu')
  })

  it('replaces an expired visit date when the tab becomes visible', async () => {
    vi.setSystemTime('2026-12-31T16:59:59Z')
    const wrapper = mount(LandingVisitSection, {
      props: {
        ...CONTACT,
        visit: { days: [5], times: ['08:00', '10:00'], maxPeople: 2 },
      },
    })
    await wrapper.get('.visit-day').trigger('click')
    await wrapper
      .get('.visit-time-choices button:nth-child(2)')
      .trigger('click')
    expect(wrapper.get('.visit-plan').text()).toContain(
      '1 Januari 2027 pukul 10.00',
    )
    vi.setSystemTime('2027-01-01T04:00:00Z')
    document.dispatchEvent(new Event('visibilitychange'))
    await nextTick()
    expect(wrapper.get('.visit-plan').text()).toContain(
      '8 Januari 2027 pukul 10.00',
    )
    expect(
      decodeURIComponent(
        wrapper.get('a[href^="mailto:"]').attributes('href') ?? '',
      ),
    ).toContain('8 Januari 2027 pukul 10.00')
  })

  it('keeps a chosen future visit date across midnight', async () => {
    vi.setSystemTime('2026-12-31T16:59:59Z')
    const wrapper = mount(LandingVisitSection, {
      props: {
        ...CONTACT,
        visit: { days: [5], times: ['08:00'], maxPeople: 2 },
      },
    })
    await wrapper.get('.visit-day:nth-child(3)').trigger('click')
    vi.setSystemTime('2027-01-01T04:00:00Z')
    document.dispatchEvent(new Event('visibilitychange'))
    await nextTick()
    expect(wrapper.get('.visit-plan').text()).toContain('15 Januari 2027')
    expect(wrapper.get('.visit-day').attributes('aria-label')).toContain(
      '8 Januari 2027',
    )
  })

  it('asks for no message when there is no way to send one', () => {
    const wrapper = mount(LandingVisitSection, {
      props: { phone: null, email: null },
    })
    expect(wrapper.text()).toContain('belum bisa dikirim')
    expect(wrapper.text()).not.toContain('Kirim pesan dulu')
  })
})

describe('the closing invitation', () => {
  it('shows the students as decoration with a kept place and still hides a lantern', async () => {
    const wrapper = mount(LandingCtaSection, {
      global: { stubs: { RouterLink: RouterLinkStub } },
    })
    const { alt, loading, width, height } = wrapper
      .get('.cta-students')
      .attributes()
    expect({ alt, loading, width, height }).toEqual({
      alt: '',
      loading: 'lazy',
      width: '640',
      height: '360',
    })
    const lantern = wrapper.get('.lantern--closing')
    await lantern.trigger('click')
    expect(lantern.attributes('aria-label')).toBe('Lentera, sudah ketemu')
  })
})
