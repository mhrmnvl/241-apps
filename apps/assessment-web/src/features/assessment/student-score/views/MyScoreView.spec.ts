// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { studentScoreApi } from '../api/studentScoreApi'
import MyScoreView from './MyScoreView.vue'

vi.mock('../api/studentScoreApi', () => ({
  studentScoreApi: {
    listMyScores: vi.fn(),
  },
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: () => false,
  }),
  useAuthSession: () => ({
    hasPermission: () => false,
  }),
}))

const mockedListMyScores = vi.mocked(studentScoreApi.listMyScores)

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(MyScoreView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
    },
  })
}

describe('MyScoreView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('groups student scores by subject and drills down into sumatif and ASAS tabs', async () => {
    mockedListMyScores.mockResolvedValue([
      {
        id: 'sc-2',
        assessmentItemId: 'item-2',
        enrollmentId: 'enr-1',
        score: 90,
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
        assessmentItem: {
          id: 'item-2',
          name: 'ASAS Matematika',
          type: 'FINAL',
          weight: 30,
          maxScore: 100,
          teachingAssignmentId: 'ta-1',
          teachingAssignment: {
            id: 'ta-1',
            classroomId: 'cls-1',
            employeeId: 'emp-1',
            semesterId: 'sem-1',
            subjectId: 'sub-1',
            passingScore: 75,
            subject: { id: 'sub-1', name: 'Matematika', code: 'MTK' },
            employee: {
              id: 'emp-1',
              userId: 'u-1',
              user: {
                id: 'u-1',
                identifier: 'guru1',
                isActive: true,
                profile: { name: 'Ust. Ahmad' },
              },
            },
          },
        },
      },
      {
        id: 'sc-1',
        assessmentItemId: 'item-1',
        enrollmentId: 'enr-1',
        score: 85,
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
        assessmentItem: {
          id: 'item-1',
          name: 'UH 1 Bahasa Arab',
          type: 'DAILY',
          weight: 20,
          maxScore: 100,
          teachingAssignmentId: 'ta-2',
          teachingAssignment: {
            id: 'ta-2',
            classroomId: 'cls-1',
            employeeId: 'emp-2',
            semesterId: 'sem-1',
            subjectId: 'sub-2',
            passingScore: 78,
            subject: { id: 'sub-2', name: 'Bahasa Arab', code: 'BAR' },
            employee: {
              id: 'emp-2',
              userId: 'u-2',
              user: {
                id: 'u-2',
                identifier: 'guru2',
                isActive: true,
                profile: { name: 'Ust. Budi' },
              },
            },
          },
        },
      },
    ])

    const wrapper = mountView()
    await flushPromises()

    expect(mockedListMyScores).toHaveBeenCalledTimes(1)
    const text = wrapper.text()
    expect(text).toContain('Bahasa Arab')
    expect(text).toContain('Matematika')
    expect(text).toContain('1 nilai')
    expect(text).toContain('90')
    expect(text.indexOf('Bahasa Arab')).toBeLessThan(text.indexOf('Matematika'))

    const rows = wrapper.findAll('tbody tr')
    await rows[0]?.trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('UH 1 Bahasa Arab')
    expect(wrapper.text()).toContain('78')

    const backBtn = wrapper.find('button[aria-label="Kembali ke Nilai"]')
    await backBtn.trigger('click')
    await flushPromises()

    const refreshedRows = wrapper.findAll('tbody tr')
    await refreshedRows[1]?.trigger('click')
    await flushPromises()

    const asasTab = wrapper
      .findAll('button[role="tab"]')
      .find((b) => b.text().includes('ASAS'))
    await asasTab?.trigger('mousedown', { button: 0 })
    await asasTab?.trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('ASAS Matematika')
  })
})
