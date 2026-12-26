// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { finalScoreApi } from '@/features/assessment/final-score'
import { rdmApi } from '@/features/assessment/rdm'
import TeachingAssessmentTab from './TeachingAssessmentTab.vue'

const permissionsState = vi.hoisted(() => ({
  granted: new Set<string>([
    'student-scores.read',
    'student-scores.update',
    'assessment-items.rdm',
  ]),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => permissionsState.granted.has(perm),
  }),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}))

const assignment = {
  id: 'ta-1',
  classroomId: 'cls-1',
  subjectId: 'sub-1',
  semesterId: 'sem-1',
  employeeId: 'emp-1',
  passingScore: 75,
  subject: { id: 'sub-1', name: 'Matematika', code: 'MTK' },
  classroom: { id: 'cls-1', code: '7A', name: 'Kelas 7A' },
} as never

function mountTab() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(TeachingAssessmentTab, {
    attachTo: document.body,
    props: {
      assignment,
      summativeItems: [],
      sasItems: [],
      loadingItems: false,
    },
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: {
        TeachingSummativeTab: true,
        TeachingSasTab: true,
        RdmPushDialog: defineComponent({
          name: 'RdmPushDialog',
          props: { open: Boolean, teachingAssignmentId: String, title: String },
          setup(props) {
            return () =>
              h('div', {
                'data-test': 'rdm-push-stub',
                'data-open': String(props.open),
                'data-ta': props.teachingAssignmentId,
              })
          },
        }),
      },
    },
  })
}

describe('TeachingAssessmentTab', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    permissionsState.granted = new Set([
      'student-scores.read',
      'student-scores.update',
      'assessment-items.rdm',
    ])
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('shows submission badge, confirms sending to homeroom, and opens RDM push when submitted', async () => {
    vi.spyOn(finalScoreApi, 'getSubject').mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      className: '7A',
      semesterName: 'Ganjil',
      academicYearName: '2026/2027',
      isLocked: false,
      school: {} as never,
      subject: {
        subjectId: 'sub-1',
        name: 'Matematika',
        code: 'MTK',
        passingScore: 75,
        canEditManual: true,
        teachingAssignmentId: 'ta-1',
        teacherName: 'Guru A',
        submission: {
          submittedAt: '2026-12-16T00:00:00Z',
          submittedByName: 'Guru A',
        },
        submissionStatus: 'SUBMITTED',
        students: [
          {
            enrollmentId: 'enr-1',
            studentName: 'Ali',
            studentNis: '001',
            summative: 82,
            sas: 80,
            calculatedScore: 81.2,
            score: 81.2,
            predicate: 'B',
            competency: 'Baik dalam Aljabar',
          } as never,
        ],
      },
    })
    vi.spyOn(rdmApi, 'getAccount').mockResolvedValue({
      configured: true,
      username: 'guru01',
      verifiedAt: '2026-12-16T00:00:00Z',
    })
    const submitSpy = vi
      .spyOn(finalScoreApi, 'submit')
      .mockResolvedValue(undefined as never)

    const wrapper = mountTab()
    await flushPromises()

    expect(wrapper.text()).toContain('Terkirim')
    expect(wrapper.text()).toContain('Baik dalam Aljabar')

    const rdmBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Kirim ke RDM'))
    expect(rdmBtn?.exists()).toBe(true)
    await rdmBtn?.trigger('click')
    expect(
      wrapper.find('[data-test="rdm-push-stub"]').attributes('data-open'),
    ).toBe('true')

    const sendBtn = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Kirim Ulang')
    await sendBtn?.trigger('click')
    await flushPromises()

    const confirmBtn = Array.from(
      document.body.querySelectorAll('button'),
    ).find((b) => b.textContent?.includes('Ya, Kirim'))
    confirmBtn?.click()
    await flushPromises()

    expect(submitSpy).toHaveBeenCalledWith('cls-1', 'sub-1', 'sem-1')
    wrapper.unmount()
  })

  it('disables send button and shows Terkunci badge when classroom is locked', async () => {
    vi.spyOn(finalScoreApi, 'getSubject').mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      className: '7A',
      semesterName: 'Ganjil',
      academicYearName: '2026/2027',
      isLocked: true,
      school: {} as never,
      subject: {
        subjectId: 'sub-1',
        name: 'Matematika',
        code: 'MTK',
        passingScore: 75,
        canEditManual: true,
        teachingAssignmentId: 'ta-1',
        teacherName: 'Guru A',
        submission: null,
        submissionStatus: 'NOT_SUBMITTED',
        students: [
          {
            enrollmentId: 'enr-1',
            studentName: 'Ali',
            studentNis: '001',
            summative: 80,
            sas: 80,
            calculatedScore: 80,
            score: 80,
            predicate: 'B',
            competency: null,
          } as never,
        ],
      },
    })
    vi.spyOn(rdmApi, 'getAccount').mockResolvedValue({
      configured: false,
      username: null,
      verifiedAt: null,
    })

    const wrapper = mountTab()
    await flushPromises()

    expect(wrapper.text()).toContain('Terkunci')
    const sendBtn = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Kirim')
    expect(sendBtn?.attributes('disabled')).toBeDefined()
    wrapper.unmount()
  })
})
