import type { components as EmployeeSchemas } from '@mts241alikhlash/employee-api'
import type { components as PresenceSchemas } from '@mts241alikhlash/presence-api'

export type EmployeeSummary = EmployeeSchemas['schemas']['EmployeeSummaryDto']
export type LatestPayslipPeriod =
  EmployeeSchemas['schemas']['LatestPayslipPeriodDto']
export type AttendanceToday = PresenceSchemas['schemas']['AttendanceTodayDto']
export type PendingLeaves = PresenceSchemas['schemas']['PendingLeavesDto']
export type MyPresenceDashboard =
  PresenceSchemas['schemas']['MyPresenceDashboardDto']
