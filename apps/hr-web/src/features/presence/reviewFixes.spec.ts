// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import {
  defaultWeek,
  mergeWorkPatternDays,
} from './work-pattern/schemas/workPatternSchemas'
import { WEEKDAY_LABEL } from './work-pattern/types'
import { workPatternRoutes } from './work-pattern/routes'
import PositionFormDialog from '../employee/position/components/PositionFormDialog.vue'
import SalaryComponentFormDialog from '../payroll/component/components/SalaryComponentFormDialog.vue'
import LeaveTypeFormDialog from './leave-type/components/LeaveTypeFormDialog.vue'
import WorkPatternAssignmentView from './work-pattern/views/WorkPatternAssignmentView.vue'
import MyLeaveView from './leave/views/MyLeaveView.vue'

const heldPermissions = new Set<string>()
const listLeaveTypesMock = vi.fn().mockResolvedValue([])

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
}))

vi.mock(
  '../employee/position-category/composables/usePositionCategories',
  () => ({
    useAllPositionCategories: () => ({
      data: { value: [{ id: 'cat-1', code: 'ACADEMIC', name: 'Akademik' }] },
    }),
  }),
)

vi.mock('./leave-type/api/leaveTypeApi', () => ({
  leaveTypeApi: {
    list: (...args: unknown[]) => listLeaveTypesMock(...args),
  },
}))

vi.mock('./leave/api/leaveApi', () => ({
  leaveApi: {
    listMine: vi.fn().mockResolvedValue([
      {
        id: 'lr-1',
        requesterId: 'u-1',
        requester: { id: 'u-1', displayName: 'Budi' },
        leaveTypeId: 'lt-1',
        leaveType: {
          id: 'lt-1',
          code: 'CUTI',
          name: 'Cuti',
          treatment: 'ON_LEAVE',
        },
        startDate: '2026-04-01',
        endDate: '2026-04-02',
        days: ['2026-04-01', '2026-04-02'],
        workingDayCount: 2,
        reason: 'Acara',
        status: 'PENDING',
        createdAt: '2026-03-20T00:00:00Z',
        updatedAt: '2026-03-20T00:00:00Z',
      },
    ]),
    listMyBalances: vi.fn().mockResolvedValue([]),
  },
}))

vi.mock('./work-pattern/api/workPatternApi', () => ({
  workPatternApi: {
    listPatterns: vi.fn().mockResolvedValue([]),
    listAssignments: vi.fn().mockResolvedValue([]),
  },
}))

describe('Whole-branch review regression checks', () => {
  it('uses Rust 0..6 Sunday-zero weekdays and merges partial pattern days to 7 entries', () => {
    const week = defaultWeek()
    expect(week.map((d) => d.weekday)).toEqual([1, 2, 3, 4, 5, 6, 0])
    expect(WEEKDAY_LABEL[0]).toBe('Minggu')
    expect(WEEKDAY_LABEL[6]).toBe('Sabtu')
    expect(WEEKDAY_LABEL[7]).toBeUndefined()

    const merged = mergeWorkPatternDays([
      { weekday: 1, isWorkingDay: true, startTime: '08:00', endTime: '15:00' },
    ])
    expect(merged).toHaveLength(7)
    expect(merged.find((d) => d.weekday === 1)?.startTime).toBe('08:00')
    expect(merged.find((d) => d.weekday === 0)?.isWorkingDay).toBe(false)
  })

  it('guards /attendance/periods route with presence-records.read', () => {
    const periodsRoute = workPatternRoutes.find(
      (r) => r.path === '/attendance/periods',
    )
    expect(periodsRoute?.meta?.requiredPermission).toBe('presence-records.read')
  })

  it('preserves boolean values in PositionFormDialog, SalaryComponentFormDialog, and LeaveTypeFormDialog', async () => {
    const posWrapper = mount(PositionFormDialog, {
      props: {
        open: true,
        isSaving: false,
        errorMessage: null,
        initialData: {
          id: 'p-1',
          name: 'Guru Nonaktif',
          isActive: false,
          category: { id: 'cat-1', code: 'ACADEMIC', name: 'Akademik' },
        },
      },
      global: {
        stubs: { DialogPortal: { template: '<div><slot /></div>' } },
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()
    expect(posWrapper.text()).toContain('Tidak Aktif')
    posWrapper.unmount()

    const compWrapper = mount(SalaryComponentFormDialog, {
      props: {
        open: true,
        isSaving: false,
        initialData: {
          id: 'c-1',
          code: 'POT_TELAT',
          name: 'Potongan Telat',
          type: 'DEDUCTION',
          driver: 'LATE_COUNT',
          isActive: true,
        },
      },
      global: {
        stubs: { DialogPortal: { template: '<div><slot /></div>' } },
      },
    })
    await flushPromises()
    const compSwitch = compWrapper.find('[role="switch"]')
    expect(compSwitch.attributes('aria-checked')).toBe('true')
    await compSwitch.trigger('click')
    await flushPromises()
    expect(compSwitch.attributes('aria-checked')).toBe('false')
    compWrapper.unmount()

    const ltWrapper = mount(LeaveTypeFormDialog, {
      props: {
        open: true,
        isSaving: false,
        initialData: {
          id: 'lt-1',
          code: 'CUTI',
          name: 'Cuti',
          treatment: 'ON_LEAVE',
          appliesTo: 'EMPLOYEE',
          consumesQuota: true,
          annualQuota: 12,
          requiresDocument: true,
          isActive: true,
        },
      },
      global: {
        stubs: { DialogPortal: { template: '<div><slot /></div>' } },
      },
    })
    await flushPromises()
    const switches = ltWrapper.findAll('[role="switch"]')
    expect(switches).toHaveLength(3)
    expect(switches.every((s) => s.attributes('aria-checked') === 'true')).toBe(
      true,
    )
    await switches[2]?.trigger('click')
    await flushPromises()
    expect(switches[2]?.attributes('aria-checked')).toBe('false')
    ltWrapper.unmount()
  })

  it('gates WorkPatternAssignmentView create on work-patterns.create', async () => {
    heldPermissions.clear()
    heldPermissions.add('work-patterns.read')
    heldPermissions.add('work-patterns.update')

    const updateOnly = mount(WorkPatternAssignmentView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()
    expect(updateOnly.text()).not.toContain('Tetapkan Pola Kerja')

    heldPermissions.add('work-patterns.create')
    const canCreate = mount(WorkPatternAssignmentView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()
    expect(canCreate.text()).toContain('Tetapkan Pola Kerja')
  })

  it('defers leave-types fetch until dialog opens and gates withdraw on leave-requests.create in MyLeaveView', async () => {
    listLeaveTypesMock.mockClear()
    heldPermissions.clear()
    heldPermissions.add('leave-requests.read-own')

    const wrapper = mount(MyLeaveView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()
    expect(listLeaveTypesMock).not.toHaveBeenCalled()
    expect(wrapper.text()).not.toContain('Tarik Pengajuan')

    heldPermissions.add('leave-requests.create')
    const writer = mount(MyLeaveView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()
    expect(writer.text()).toContain('Tarik Pengajuan')
  })
})
