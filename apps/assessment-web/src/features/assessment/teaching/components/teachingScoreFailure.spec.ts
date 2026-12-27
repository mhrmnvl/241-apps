// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { finalScoreApi } from '@/features/assessment/final-score'
import TeachingAssessmentTab from './TeachingAssessmentTab.vue'
import TeachingClassDetailTab from './TeachingClassDetailTab.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (code: string) => code === 'student-scores.read',
  }),
}))

const REASON = 'Profil madrasah belum diisi.'
const EMPTY = 'Belum ada siswa terdaftar.'

const answer = {
  isLocked: false,
  subject: { submissionStatus: 'NOT_SUBMITTED', students: [] },
} as never

function mountTab(
  tab: typeof TeachingAssessmentTab | typeof TeachingClassDetailTab,
) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(tab as typeof TeachingAssessmentTab, {
    props: {
      assignment: {
        id: 'ta-1',
        classroomId: 'cls-1',
        subjectId: 'sub-1',
        semesterId: 'sem-1',
      } as never,
      summativeItems: [],
      sasItems: [],
      loadingItems: false,
    },
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

describe.each([
  ['class details', TeachingClassDetailTab],
  ['assessment', TeachingAssessmentTab],
])('the %s tab when the scores do not load', (_, tab) => {
  beforeEach(() => vi.restoreAllMocks())

  it('says why instead of showing an empty class, and loads again', async () => {
    const load = vi
      .spyOn(finalScoreApi, 'getSubject')
      .mockRejectedValueOnce(new ServiceRequestError(404, { message: REASON }))
      .mockResolvedValue(answer)
    const wrapper = mountTab(tab)
    await flushPromises()

    expect(wrapper.get('[role=alert]').text()).toContain(REASON)
    expect(wrapper.text()).not.toContain(EMPTY)
    expect(wrapper.text()).not.toContain('0 siswa')

    await wrapper.get('[role=alert] button').trigger('click')
    await flushPromises()

    expect(load).toHaveBeenCalledTimes(2)
    expect(wrapper.find('[role=alert]').exists()).toBe(false)
    expect(wrapper.text()).toContain(EMPTY)
    wrapper.unmount()
  })
})

it('counts a class without students as zero once the scores are there', async () => {
  vi.spyOn(finalScoreApi, 'getSubject').mockResolvedValue(answer)
  const wrapper = mountTab(TeachingClassDetailTab)
  expect(wrapper.text()).not.toContain('0 siswa')
  await flushPromises()
  expect(wrapper.text()).toContain('0 siswa')
  wrapper.unmount()
})
