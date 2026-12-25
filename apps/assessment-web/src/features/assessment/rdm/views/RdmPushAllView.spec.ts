// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import RdmPushAllView from './RdmPushAllView.vue'
import { rdmApi } from '../api/rdmApi'
import { semesterApi } from '@/features/lookup/semester'
import type { RdmPushStatusRowDto } from '../types'

const permissionsState = vi.hoisted(() => ({
  granted: new Set<string>([
    'assessment-items.rdm',
    'assessment-items.rdm-push-all',
    'semesters.read',
  ]),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => permissionsState.granted.has(perm),
  }),
  useAuthSession: () => ({
    hasPermission: (perm: string) => permissionsState.granted.has(perm),
  }),
}))

const makeRow = (id: string, batchId?: string): RdmPushStatusRowDto => ({
  teachingAssignmentId: id,
  className: 'IX-A',
  subjectName: `Mapel ${id}`,
  teacherName: 'Noval',
  accountVerified: true,
  hasSnapshot: true,
  status: batchId ? 'SUCCESS' : 'READY',
  lastPush: batchId
    ? {
        status: 'SUCCESS',
        step: null,
        refusal: null,
        batchId,
        createdAt: '2026-12-12T09:00:00.000Z',
      }
    : null,
})

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(RdmPushAllView, {
    attachTo: document.body,
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: { DialogPortal: { template: '<div><slot /></div>' } },
    },
  })
}

describe('RdmPushAllView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    permissionsState.granted = new Set([
      'assessment-items.rdm',
      'assessment-items.rdm-push-all',
      'semesters.read',
    ])
    vi.spyOn(rdmApi, 'getAccount').mockResolvedValue({
      configured: true,
      username: 'operator',
      verifiedAt: '2026-12-12T08:00:00.000Z',
    })
  })

  afterEach(() => {
    vi.useRealTimers()
    document.body.innerHTML = ''
  })

  it('shows inline alert and disables push-all when semesters.read is missing', async () => {
    permissionsState.granted = new Set([
      'assessment-items.rdm',
      'assessment-items.rdm-push-all',
    ])
    const semSpy = vi.spyOn(semesterApi, 'listAll')
    const statusSpy = vi.spyOn(rdmApi, 'pushStatus')

    const wrapper = mountView()
    await flushPromises()

    expect(semSpy).not.toHaveBeenCalled()
    expect(statusSpy).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('semesters.read')
    const btn = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Kirim')
    expect(btn?.attributes('disabled')).toBeDefined()
    wrapper.unmount()
  })

  it('starts HTTP 202 batch and polls every 3000ms until every row matches batchId, then stops', async () => {
    vi.useFakeTimers()
    vi.spyOn(semesterApi, 'listAll').mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 'st-1',
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 'st-1', code: 'ODD', name: 'Ganjil', sequence: 1 },
      },
    ])
    const statusSpy = vi
      .spyOn(rdmApi, 'pushStatus')
      .mockResolvedValueOnce([makeRow('a'), makeRow('b')])
      .mockResolvedValueOnce([makeRow('a', 'batch-1'), makeRow('b')])
      .mockResolvedValue([makeRow('a', 'batch-1'), makeRow('b', 'batch-1')])
    const pushAllSpy = vi
      .spyOn(rdmApi, 'pushAll')
      .mockResolvedValue({ batchId: 'batch-1' })

    const wrapper = mountView()
    await flushPromises()

    const openDialogBtn = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Kirim')
    await openDialogBtn?.trigger('click')
    await flushPromises()

    const checkbox = wrapper.find('button[role="checkbox"]')
    await checkbox.trigger('click')
    const confirmBtns = wrapper
      .findAll('button')
      .filter((b) => b.text().trim() === 'Kirim')
    await confirmBtns.at(-1)?.trigger('click')
    await flushPromises()

    expect(pushAllSpy).toHaveBeenCalledWith('sem-1', true)

    await vi.advanceTimersByTimeAsync(3000)
    await flushPromises()
    await vi.advanceTimersByTimeAsync(3000)
    await flushPromises()

    const settledCalls = statusSpy.mock.calls.length
    expect(settledCalls).toBeGreaterThanOrEqual(3)

    await vi.advanceTimersByTimeAsync(9000)
    await flushPromises()
    expect(statusSpy.mock.calls.length).toBe(settledCalls)
    wrapper.unmount()
  })
})
