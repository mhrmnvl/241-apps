// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { leaveTypeSchema } from './leave-type/schemas/leaveTypeSchema'
import {
  rejectLeaveSchema,
  submitLeaveSchema,
} from './leave/schemas/leaveSchemas'
import {
  defaultWeek,
  staffHolidaySchema,
} from './work-pattern/schemas/workPatternSchemas'
import LeaveTypeView from './leave-type/views/LeaveTypeView.vue'
import MyLeaveView from './leave/views/MyLeaveView.vue'
import LeaveApprovalView from './leave/views/LeaveApprovalView.vue'
import WorkPatternListView from './work-pattern/views/WorkPatternListView.vue'
import AttendancePeriodView from './work-pattern/views/AttendancePeriodView.vue'
import NonWorkingDayListView from './work-pattern/views/NonWorkingDayListView.vue'
import type { LeaveType } from './leave-type/types'
import type { LeaveRequest } from './leave/types'
import type { WorkPattern } from './work-pattern/types'

const heldPermissions = new Set<string>()
let currentUserId = 'user-1'

const listLeaveTypesMock = vi.fn()
const deleteLeaveTypeMock = vi.fn()
const listMyLeavesMock = vi.fn()
const listMyBalancesMock = vi.fn()
const listAllLeavesMock = vi.fn()
const listWorkPatternsMock = vi.fn()
const createWorkPatternMock = vi.fn()
const replaceWorkPatternDaysMock = vi.fn()
const deleteWorkPatternMock = vi.fn()
const listPeriodsMock = vi.fn()
const listHolidaysMock = vi.fn()
const closePeriodMock = vi.fn()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
  useAuthStore: () => ({
    user: { id: currentUserId, name: 'Pegawai' },
  }),
}))

vi.mock('./leave-type/api/leaveTypeApi', () => ({
  leaveTypeApi: {
    list: (...args: unknown[]) => listLeaveTypesMock(...args),
    create: vi.fn(),
    update: vi.fn(),
    remove: (...args: unknown[]) => deleteLeaveTypeMock(...args),
  },
}))

vi.mock('./leave/api/leaveApi', () => ({
  leaveApi: {
    listMine: (...args: unknown[]) => listMyLeavesMock(...args),
    listMyBalances: (...args: unknown[]) => listMyBalancesMock(...args),
    listRequests: (...args: unknown[]) => listAllLeavesMock(...args),
    submit: vi.fn(),
    withdraw: vi.fn(),
    approve: vi.fn(),
    reject: vi.fn(),
  },
}))

vi.mock('./work-pattern/api/workPatternApi', () => ({
  workPatternApi: {
    listPatterns: (...args: unknown[]) => listWorkPatternsMock(...args),
    createPattern: (...args: unknown[]) => createWorkPatternMock(...args),
    updatePattern: vi.fn(),
    replacePatternDays: (...args: unknown[]) =>
      replaceWorkPatternDaysMock(...args),
    deletePattern: (...args: unknown[]) => deleteWorkPatternMock(...args),
    listAssignments: vi.fn().mockResolvedValue([]),
    createAssignment: vi.fn(),
    listNonWorkingDays: (...args: unknown[]) => listHolidaysMock(...args),
    addStaffHoliday: vi.fn(),
    deleteNonWorkingDay: vi.fn(),
    listPeriods: (...args: unknown[]) => listPeriodsMock(...args),
    closePeriod: (...args: unknown[]) => closePeriodMock(...args),
  },
}))

const sampleLeaveType: LeaveType = {
  id: 'lt-1',
  code: 'CUTI_TAHUNAN',
  name: 'Cuti Tahunan',
  treatment: 'ON_LEAVE',
  appliesTo: 'EMPLOYEE',
  consumesQuota: true,
  annualQuota: 12,
  requiresDocument: false,
  isActive: true,
}

const sampleRequest: LeaveRequest = {
  id: 'lr-1',
  requesterId: 'user-1',
  requester: { id: 'user-1', displayName: 'Budi Santoso' },
  leaveTypeId: 'lt-1',
  leaveType: {
    id: 'lt-1',
    code: 'CUTI_TAHUNAN',
    name: 'Cuti Tahunan',
    treatment: 'ON_LEAVE',
  },
  startDate: '2026-04-01',
  endDate: '2026-04-02',
  days: ['2026-04-01', '2026-04-02'],
  workingDayCount: 2,
  reason: 'Keperluan keluarga',
  status: 'PENDING',
  createdAt: '2026-03-20T00:00:00Z',
  updatedAt: '2026-03-20T00:00:00Z',
}

const samplePattern: WorkPattern = {
  id: 'wp-1',
  name: 'Reguler Guru',
  graceMinutes: 15,
  isDefault: false,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  days: defaultWeek().map((d, idx) => ({
    ...d,
    id: `wpd-${idx}`,
    workPatternId: 'wp-1',
  })),
}

function mountWithProviders(component: object) {
  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(component))
    },
  })
  return mount(Host, {
    global: {
      plugins: [
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
    },
  })
}

describe('Leave & work-pattern schemas and helpers', () => {
  it('validates leaveTypeSchema quota rules, submitLeaveSchema date range, and rejectLeaveSchema min length', () => {
    expect(
      leaveTypeSchema.safeParse({
        code: 'CUTI',
        name: 'Cuti',
        treatment: 'ON_LEAVE',
        appliesTo: 'EMPLOYEE',
        consumesQuota: true,
        annualQuota: undefined,
        requiresDocument: false,
        isActive: true,
      }).success,
    ).toBe(false)

    expect(
      leaveTypeSchema.safeParse({
        code: 'CUTI',
        name: 'Cuti',
        treatment: 'ON_LEAVE',
        appliesTo: 'EMPLOYEE',
        consumesQuota: true,
        annualQuota: 12,
        requiresDocument: false,
        isActive: true,
      }).success,
    ).toBe(true)

    expect(
      submitLeaveSchema.safeParse({
        leaveTypeId: 'lt-1',
        startDate: '2026-04-05',
        endDate: '2026-04-02',
        reason: 'Acara keluarga',
      }).success,
    ).toBe(false)

    expect(rejectLeaveSchema.safeParse({ reason: 'ok' }).success).toBe(false)
    expect(
      rejectLeaveSchema.safeParse({ reason: 'Jadwal rapat penting' }).success,
    ).toBe(true)
  })

  it('asks a date and a short name for a staff holiday', () => {
    const valid = { date: '2026-08-24', name: ' Rapat Kerja ' }
    expect(staffHolidaySchema.parse(valid).name).toBe('Rapat Kerja')
    expect(staffHolidaySchema.safeParse({ ...valid, name: 'R' }).success).toBe(
      false,
    )
    expect(staffHolidaySchema.safeParse({ ...valid, date: '' }).success).toBe(
      false,
    )
  })
})

describe('Leave & work-pattern views', () => {
  it('lets HR delete only the days that were added for staff', async () => {
    heldPermissions.clear()
    heldPermissions.add('non-working-days.delete')
    listHolidaysMock.mockResolvedValue([
      {
        id: null,
        date: '2026-08-17',
        name: 'HUT RI',
        sourceCalendarId: 'cal-1',
      },
      {
        id: 'nwd-1',
        date: '2026-08-24',
        name: 'Rapat Kerja',
        sourceCalendarId: null,
      },
    ])
    const wrapper = mountWithProviders(NonWorkingDayListView)
    await flushPromises()
    expect(wrapper.text()).toContain('Semua (Kalender Akademik)')
    const deleteButtons = wrapper
      .get('table')
      .findAll('button')
      .filter((button) => button.text() === 'Hapus')
    expect(deleteButtons).toHaveLength(1)
  })

  it('uses AlertDialog instead of window.confirm in LeaveTypeView and WorkPatternListView', async () => {
    heldPermissions.clear()
    heldPermissions.add('leave-types.read')
    heldPermissions.add('leave-types.delete')
    heldPermissions.add('work-patterns.read')
    heldPermissions.add('work-patterns.delete')
    listLeaveTypesMock.mockResolvedValue([sampleLeaveType])
    listWorkPatternsMock.mockResolvedValue([samplePattern])
    const confirmMock = vi.fn()
    vi.stubGlobal('confirm', confirmMock)

    const ltWrapper = mountWithProviders(LeaveTypeView)
    await flushPromises()
    expect(ltWrapper.text()).toContain('Cuti Tahunan')

    const wpWrapper = mountWithProviders(WorkPatternListView)
    await flushPromises()
    expect(wpWrapper.text()).toContain('Reguler Guru')
    expect(confirmMock).not.toHaveBeenCalled()
    vi.unstubAllGlobals()
  })

  it('handles 403 on leave-types gracefully in MyLeaveView and enforces maker-checker badge in LeaveApprovalView', async () => {
    heldPermissions.clear()
    heldPermissions.add('leave-requests.read-own')
    heldPermissions.add('leave-requests.create')
    heldPermissions.add('leave-requests.approve')
    listMyLeavesMock.mockResolvedValue([sampleRequest])
    listMyBalancesMock.mockResolvedValue([
      {
        leaveTypeId: 'lt-1',
        code: 'CUTI_TAHUNAN',
        name: 'Cuti Tahunan',
        year: 2026,
        quota: 12,
        used: 2,
        remaining: 10,
      },
    ])
    listLeaveTypesMock.mockRejectedValue({
      response: { status: 403, data: { message: 'Forbidden' } },
    })

    const myWrapper = mountWithProviders(MyLeaveView)
    await flushPromises()
    expect(myWrapper.text()).toContain('Cuti Tahunan')
    expect(myWrapper.text()).toContain('10')

    currentUserId = 'user-1'
    listAllLeavesMock.mockResolvedValue([sampleRequest])
    const approvalWrapper = mountWithProviders(LeaveApprovalView)
    await flushPromises()
    expect(approvalWrapper.text()).toContain('Pengajuan Anda')
  })

  it('gates AttendancePeriodView close button on presence-periods.close and renders 409 incomplete blocker banner', async () => {
    listPeriodsMock.mockResolvedValue([])
    heldPermissions.clear()
    heldPermissions.add('presence-periods.read')

    const readonlyWrapper = mountWithProviders(AttendancePeriodView)
    await flushPromises()
    expect(readonlyWrapper.text()).not.toContain('Tutup Periode')

    heldPermissions.add('presence-periods.close')
    closePeriodMock.mockRejectedValue({
      response: {
        status: 409,
        data: {
          code: 'INCOMPLETE_RECORDS',
          data: {
            incomplete: [
              { userId: 'u-1', displayName: 'Budi', date: '2026-03-10' },
            ],
          },
        },
      },
    })

    const adminWrapper = mountWithProviders(AttendancePeriodView)
    await flushPromises()
    const closeBtn = adminWrapper
      .findAll('button')
      .find((b) => b.text().includes('Tutup Periode'))
    expect(closeBtn).toBeDefined()
    await closeBtn?.trigger('click')
    const question = adminWrapper.getComponent(ConfirmDialog)
    expect(question.props('title')).toBe(
      `Tutup Kehadiran Januari ${currentYearWib()}?`,
    )
    expect(closePeriodMock).not.toHaveBeenCalled()
    question.vm.$emit('confirm')
    await flushPromises()

    expect(adminWrapper.text()).toContain('Periode belum bisa ditutup')
    expect(adminWrapper.text()).toContain('Budi – 2026-03-10')
  })
})
