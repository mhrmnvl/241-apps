// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { agendaApi } from '@/features/agenda/api/agendaApi'
import { prayerCalendarApi } from '@/shared/api/prayerCalendarApi'
import {
  arrowEnds,
  expectArrow,
  expectArrowForEach,
  layOut,
  screen,
} from '@/test/arrowLayout'
import {
  mountLoaded,
  mountWithQueries,
  SAMPLE_CALENDAR,
} from '@/test/prayerCalendar'
import { SAMPLE_ACHIEVEMENTS, SAMPLE_TIMETABLE } from '@/test/academicParts'
import { SAMPLE_TITLES } from '@/test/servedParts'
import { createMemoryHistory, createRouter } from 'vue-router'
import { landingApi } from '../api/landingApi'
import { EXAMPLE_VISIT } from '@/features/school-profile/utils/profileExamples'
import {
  SAMPLE_NEEDS,
  SAMPLE_ROLES,
} from '@/features/school-profile/utils/structureExamples'
import LandingAchievementsSection from './LandingAchievementsSection.vue'
import LandingCalendarSection from './LandingCalendarSection.vue'
import LandingClubsSection from './LandingClubsSection.vue'
import LandingCurriculumSection from './LandingCurriculumSection.vue'
import LandingFacilitiesSection from './LandingFacilitiesSection.vue'
import LandingGraduatesSection from './LandingGraduatesSection.vue'
import LandingJourneySection from './LandingJourneySection.vue'
import LandingLettersSection from './LandingLettersSection.vue'
import LandingLibrarySection from './LandingLibrarySection.vue'
import LandingPeopleSection from './LandingPeopleSection.vue'
import LandingSafetySection from './LandingSafetySection.vue'
import LandingSchoolTypeSection from './LandingSchoolTypeSection.vue'
import LandingStoriesSection from './LandingStoriesSection.vue'
import LandingStructureSection from './LandingStructureSection.vue'
import LandingTimetableSection from './LandingTimetableSection.vue'
import LandingUniformSection from './LandingUniformSection.vue'
import LandingVisionSection from './LandingVisionSection.vue'
import LandingVisitorGuide from './LandingVisitorGuide.vue'
import LandingVisitSection from './LandingVisitSection.vue'
import LandingWorksSection from './LandingWorksSection.vue'

import {
  clubs,
  facilities,
  graduates,
  letters,
  messages,
  milestones,
  workCounts,
} from '@/test/publishedSchoolParts'

const TAB = '.marker-tab'
const contact = { phone: null, email: null }
const about = {
  principalGreetingTitle: null,
  principalGreetingBody: null,
  principalPhotoFileId: null,
  history: null,
  vision: 'Visi madrasah.',
  missions: ['Misi madrasah.'],
  accreditation: null,
  serviceHours: null,
}
const grade = { level: 7, curriculumName: null, subjectGroups: [] }
const academic = {
  academicYear: null,
  curricula: [],
  primaryCurriculumName: null,
  classroomCount: 0,
  classrooms: [],
  subjectCount: 0,
  grades: [
    { ...grade, id: 'g7', name: 'Kelas 7' },
    { ...grade, id: 'g8', name: 'Kelas 8' },
  ],
  extracurriculars: [{ id: 'x', name: 'Pramuka', description: null }],
}

beforeEach(() => {
  vi.spyOn(landingApi, 'getLibraryTitles').mockResolvedValue(SAMPLE_TITLES)
  vi.useFakeTimers({ toFake: ['Date'], now: new Date('2026-12-30T01:00:00Z') })
})

afterEach(() => {
  document.body.innerHTML = ''
  vi.useRealTimers()
  vi.restoreAllMocks()
})

describe('the arrow from a choice to its result', () => {
  it.each([
    ['timetable', LandingTimetableSection, TAB, '.lessons'],
    ['map', LandingFacilitiesSection, '.campus-pin', '.campus-name'],
    ['library', LandingLibrarySection, '.book', '.library-open'],
    ['graduates', LandingGraduatesSection, 'button', '.graduates-name'],
    ['journey', LandingJourneySection, '.journey-stop', '.journey-title'],
    ['safety', LandingSafetySection, TAB, '.safety-steps li:first-child'],
    ['grade', LandingSchoolTypeSection, TAB, '.entry-stop:first-child img'],
    ['achievements', LandingAchievementsSection, TAB, '.shelf-item'],
    ['letters', LandingLettersSection, '.landing-option', '.letters-needs'],
    ['day of a visit', LandingVisitSection, '.visit-day', '.visit-ticket'],
    [
      'hour of a visit',
      LandingVisitSection,
      '.visit-time-choices button',
      '.visit-ticket',
    ],
    [
      'visitor',
      LandingVisitorGuide,
      '.visitor-tabs button',
      '.visitor-group--selected',
    ],
    ['clubs', LandingClubsSection, '.marker-chip', '.club'],
    ['vision', LandingVisionSection, TAB, '.vision-gate'],
  ])('%s: runs for every option', async (_, component, options, result) => {
    layOut(options, result)
    const wrapper = mount(component, {
      attachTo: document.body,
      props: {
        ...contact,
        visit: EXAMPLE_VISIT,
        about,
        leadership: [],
        classroom: SAMPLE_TIMETABLE[0],
        classNames: ['VII-A', 'VIII, B'],
        achievements: [...SAMPLE_ACHIEVEMENTS, ...SAMPLE_ACHIEVEMENTS],
        hasTimetable: true,
        extracurriculars: clubs,
        facilities,
        graduates,
        letters,
        milestones,
      },
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
        stubs: { RouterLink: RouterLinkStub },
      },
    })
    await flushPromises()
    screen.resize()
    await expectArrowForEach(wrapper, options)
  })

  it('runs from every kind of work to its paper', async () => {
    vi.spyOn(landingApi, 'getWorks').mockResolvedValue({
      data: [],
      meta: { page: 1, limit: 1, total: 1, counts: workCounts },
    })
    const wrapper = await mountLoaded(LandingWorksSection)
    document.body.append(wrapper.element)
    layOut('.work-note', '.work-paper')
    screen.resize()
    await flushPromises()
    expect(wrapper.findAll('.work-note')).toHaveLength(6)
    await expectArrowForEach(wrapper, '.work-note')
  })

  it('points at both outfits, and at the one jacket without a bracket', async () => {
    layOut(TAB, '.uniform-target')
    const wrapper = mount(LandingUniformSection, {
      attachTo: document.body,
      props: { uniforms: [{ dayOfWeek: 1, outfit: 'WHITE_BROWN' }] },
    })
    for (const [place, tab] of wrapper.findAll(TAB).entries()) {
      await tab.trigger('click')
      await flushPromises()
      expectArrow(wrapper, place)
      expect(wrapper.find('.choice-arrow-bracket').exists()).toBe(
        tab.text() !== 'Jas',
      )
    }
  })

  it('runs from every group to its people', async () => {
    vi.spyOn(landingApi, 'getEmployeeMessages').mockResolvedValue(messages)
    const wrapper = await mountLoaded(LandingPeopleSection, { leadership: [] })
    document.body.append(wrapper.element)
    layOut(TAB, '.people-grid .person-arch')
    screen.resize()
    await flushPromises()
    expect(wrapper.findAll(TAB)).toHaveLength(3)
    for (const [index, tab] of wrapper.findAll(TAB).entries()) {
      await tab.trigger('click')
      await flushPromises()
      expectArrow(wrapper, index)
    }
  })

  it('runs from every tab of the curriculum to the notebook', async () => {
    layOut(TAB, '.curriculum-notebook')
    const wrapper = mount(LandingCurriculumSection, {
      attachTo: document.body,
      props: { academic, loading: false, error: false },
    })
    await expectArrowForEach(wrapper, TAB, 'mousedown')
  })

  it('runs from every day of the calendar to its date', async () => {
    vi.spyOn(prayerCalendarApi, 'get').mockResolvedValue(SAMPLE_CALENDAR)
    vi.spyOn(agendaApi, 'listPublic').mockResolvedValue({
      data: [],
      meta: { page: 1, limit: 20, total: 0 },
    })
    const wrapper = await mountLoaded(LandingCalendarSection, { entries: [] })
    document.body.append(wrapper.element)
    layOut('.calendar-day', '.calendar-date')
    expect(wrapper.findAll('.calendar-day')).toHaveLength(31)
    await expectArrowForEach(wrapper, '.calendar-day')
    expect(wrapper.get('.calendar-note').text()).toBe('tanggal ini')
    await wrapper.get('[aria-label="Bulan berikutnya"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('.choice-arrow-line').exists()).toBe(false)
  })

  it('runs from every need to the person, and from a person to the text', async () => {
    const pressed = '.structure-role[aria-pressed="true"]'
    layOut('.marker-chip', pressed)
    const wrapper = mount(LandingStructureSection, {
      attachTo: document.body,
      props: { structure: { roles: SAMPLE_ROLES, needs: SAMPLE_NEEDS } },
      global: {
        plugins: [
          createRouter({
            history: createMemoryHistory(),
            routes: [{ path: '/:page*', component: { template: '<i />' } }],
          }),
        ],
      },
    })
    await expectArrowForEach(wrapper, '.marker-chip')
    layOut('.structure-role', '.structure-detail .campus-name')
    await expectArrowForEach(wrapper, '.structure-role')
  })

  it('runs from a pressed layer of the gate to its text', async () => {
    const wrapper = mount(LandingVisionSection, {
      attachTo: document.body,
      props: { about },
    })
    wrapper.get('.marker-tabs').element.remove()
    layOut(
      '.vision-band--active text',
      '.vision-statement, .vision-list li:first-child',
    )
    for (const layer of wrapper.findAll('.vision-band')) {
      await layer.trigger('click')
      await flushPromises()
      expectArrow(wrapper, 0)
    }
  })

  it('starts at the last chosen club filter and goes when none is left', async () => {
    layOut('.marker-chip', '.club')
    const wrapper = mount(LandingClubsSection, {
      attachTo: document.body,
      props: { extracurriculars: clubs },
    })
    expect(wrapper.find('.choice-arrow-line').exists()).toBe(false)
    const chips = wrapper.findAll('.marker-chip')
    for (const [press, start] of [
      [0, 0],
      [3, 3],
      [3, 0],
    ] as const) {
      await chips[press]?.trigger('click')
      await flushPromises()
      expectArrow(wrapper, start)
    }
    await chips[0]?.trigger('click')
    await flushPromises()
    expect(arrowEnds(wrapper).startX).toBeNaN()
  })

  it('leaves the story to the tail of its bubble', () => {
    vi.spyOn(landingApi, 'getStories').mockReturnValue(new Promise(vi.fn()))
    const wrapper = mountWithQueries(LandingStoriesSection)
    expect(wrapper.find('.choice-arrow').exists()).toBe(false)
  })
})
