// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import ExamListView from './ExamListView.vue'

const listExams = vi.hoisted(() => vi.fn())

vi.mock('vue-router', () => ({ useRouter: () => ({ push: vi.fn() }) }))

vi.mock('../services/studentExamService', () => ({
  studentExamService: { listExams },
}))

describe('ExamListView', () => {
  beforeEach(() => vi.stubEnv('TZ', 'Asia/Jayapura'))
  afterEach(() => vi.unstubAllEnvs())

  it('student exam list shows WIB under another zone', async () => {
    expect(new Date().getTimezoneOffset()).toBe(-540)
    listExams.mockResolvedValue([
      {
        id: 's1',
        title: 'Matematika',
        type: 'PTS',
        status: 'OPEN',
        startsAt: '2026-12-22T01:00:00Z',
        endsAt: '2026-12-22T02:30:00Z',
      },
    ])
    const wrapper = mount(ExamListView)
    await flushPromises()
    expect(wrapper.text()).toContain('Sel, 22 Des 2026, 08.00 – 09.30 WIB')
  })
})
