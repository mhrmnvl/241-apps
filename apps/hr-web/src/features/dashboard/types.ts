import type { components as HrSchemas } from '@mts241alikhlash/hr-api'
import type { components as PresenceSchemas } from '@mts241alikhlash/presence-api'

export type EmployeeSummary = HrSchemas['schemas']['EmployeeSummaryDto']
export type LatestPayslipPeriod = HrSchemas['schemas']['LatestPayslipPeriodDto']
export type AttendanceToday = PresenceSchemas['schemas']['AttendanceTodayDto']
export type PendingLeaves = PresenceSchemas['schemas']['PendingLeavesDto']
export type MyPresenceDashboard =
  PresenceSchemas['schemas']['MyPresenceDashboardDto']
