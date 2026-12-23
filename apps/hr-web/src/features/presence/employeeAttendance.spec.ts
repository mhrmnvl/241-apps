// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import {
  buildCorrectionPayload,
  buildManualEntryPayload,
  hasAttendanceAnomaly,
  hasLeaveConflict,
} from './employee-attendance/schemas/attendanceSchemas'
import EmployeeAttendanceView from './employee-attendance/views/EmployeeAttendanceView.vue'
import MonthlyRecapView from './employee-attendance/views/MonthlyRecapView.vue'
import MyAttendanceView from './employee-attendance/views/MyAttendanceView.vue'
import type { DailyPresenceItem } from './employee-attendance/types'
import { downloadCsv } from '@mts241alikhlash/web-shared/utils/download'

const heldPermissions = new Set<string>()
const listDayMock = vi.fn()
const getRecapMock = vi.fn()
const exportRecapMock = vi.fn()
const getMineMock = vi.fn()

vi.mock('@mts241alikhlash/web-shared/utils/download', () => ({
  downloadCsv: vi.fn(),
  downloadBlob: vi.fn(),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
}))

vi.mock('@/features/lookup/composables/useLookups', () => ({
  useEmployeeLookup: () => ({
    data: {
      value: [{ userId: 'u-1', name: 'Budi Santoso', username: '198001' }],
    },
    isPending: { value: false },
  }),
}))

vi.mock('./employee-attendance/api/employeeAttendanceApi', () => ({
  employeeAttendanceApi: {
    listByDate: (...args: unknown[]) => listDayMock(...args),
    getDetail: vi.fn(),
    createManual: vi.fn(),
    correct: vi.fn(),
    getRecap: (...args: unknown[]) => getRecapMock(...args),
    exportRecap: (...args: unknown[]) => exportRecapMock(...args),
    getMine: (...args: unknown[]) => getMineMock(...args),
  },
}))

const sampleAnomalyRow: DailyPresenceItem = {
  id: 'dp-1',
  userId: 'u-1',
  subjectType: 'EMPLOYEE',
  date: '2026-03-10',
  checkInAt: '2026-03-10T00:05:00Z',
  checkOutAt: null,
  checkInSource: 'SCAN',
  checkOutSource: null,
  status: 'PRESENT',
  statusSource: 'SCAN',
  lateMinutes: 0,
  earlyLeaveMinutes: 0,
  leaveRequestId: null,
  workPatternId: null,
  note: null,
  corrected: false,
  createdAt: '2026-03-10T00:05:00Z',
  updatedAt: '2026-03-10T00:05:00Z',
  holder: { id: 'u-1', displayName: 'Budi Santoso', username: '198001' },
}

describe('Employee attendance Jakarta time & diff payloads', () => {
  it('submits manual entry timestamps with Asia/Jakarta +07:00 offset', () => {
    const payload = buildManualEntryPayload({
      userId: 'u-1',
      date: '2026-03-10',
      status: 'PRESENT',
      checkInAt: '07:15',
      checkOutAt: '14:30',
      reason: 'Lupa tap kartu',
    })
    expect(payload.subjectType).toBe('EMPLOYEE')
    expect(payload.checkInAt).toBe('2026-03-10T07:15:00+07:00')
    expect(payload.checkOutAt).toBe('2026-03-10T14:30:00+07:00')
  })

  it('sends only changed fields + reason on correction PATCH', () => {
    const patch = buildCorrectionPayload(sampleAnomalyRow, {
      checkInAt: '07:05',
      checkOutAt: '14:00',
      status: 'PRESENT',
      note: '',
      reason: 'Tap pulang gagal',
    })
    expect(patch).toEqual({
      checkOutAt: '2026-03-10T14:00:00+07:00',
      reason: 'Tap pulang gagal',
    })
    expect(patch.checkInAt).toBeUndefined()
    expect(patch.status).toBeUndefined()
  })

  it('detects missing-pair anomaly and leave conflict', () => {
    expect(hasAttendanceAnomaly(sampleAnomalyRow)).toBe(true)
    expect(
      hasAttendanceAnomaly({
        ...sampleAnomalyRow,
        checkOutAt: '2026-03-10T07:00:00Z',
      }),
    ).toBe(false)
    expect(hasLeaveConflict(sampleAnomalyRow)).toBe(false)
    expect(hasLeaveConflict({ ...sampleAnomalyRow, status: 'ON_LEAVE' })).toBe(
      true,
    )
  })
})

describe('Employee attendance views', () => {
  it('displays anomaly warning banner in EmployeeAttendanceView', async () => {
    heldPermissions.clear()
    heldPermissions.add('presence-records.read')
    heldPermissions.add('presence-records.create')
    heldPermissions.add('presence-records.update')
    listDayMock.mockResolvedValue([sampleAnomalyRow])

    const wrapper = mount(EmployeeAttendanceView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Budi Santoso')
    expect(wrapper.text()).toContain('1 catatan perlu diperiksa')
  })

  it('exports monthly recap CSV via downloadCsv with filename rekap-kehadiran-Y-M.csv', async () => {
    getRecapMock.mockResolvedValue({
      period: { year: 2026, month: 3, workingDays: 22, status: 'OPEN' },
      rows: [
        {
          userId: 'u-1',
          displayName: 'Budi Santoso',
          presentDays: 20,
          absentDays: 0,
          lateCount: 1,
          lateMinutes: 10,
          earlyLeaveCount: 0,
          leaveDays: 1,
          officialDutyDays: 1,
          attendanceRate: 95.5,
        },
      ],
    })
    exportRecapMock.mockResolvedValue([
      {
        Nama: 'Budi Santoso',
        Hadir: 20,
        Alpa: 0,
        Terlambat: 1,
        'Menit Terlambat': 10,
        'Pulang Cepat': 0,
        Izin: 1,
        'Dinas Luar': 1,
        'Persentase Kehadiran': 95.5,
      },
    ])
    vi.mocked(downloadCsv).mockClear()

    const wrapper = mount(MonthlyRecapView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('22 Hari Kerja')
    const exportBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Ekspor CSV'))
    await exportBtn?.trigger('click')
    await flushPromises()

    expect(downloadCsv).toHaveBeenCalledTimes(1)
    expect(vi.mocked(downloadCsv).mock.calls[0]?.[0]).toMatch(
      /^rekap-kehadiran-\d{4}-\d+\.csv$/,
    )
  })

  it('computes MyAttendanceView summary totals correctly', async () => {
    getMineMock.mockResolvedValue({
      year: 2026,
      month: 3,
      days: [
        { ...sampleAnomalyRow, status: 'PRESENT', lateMinutes: 0 },
        { ...sampleAnomalyRow, id: 'dp-2', status: 'LATE', lateMinutes: 15 },
        { ...sampleAnomalyRow, id: 'dp-3', status: 'ABSENT', lateMinutes: 0 },
      ],
    })

    const wrapper = mount(MyAttendanceView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Hadir')
    expect(wrapper.text()).toContain('15')
  })
})
