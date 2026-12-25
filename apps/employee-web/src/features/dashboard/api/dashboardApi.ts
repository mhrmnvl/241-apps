import { employeeClient, presenceClient, unwrap } from '@/shared/api/clients'
import type {
  AttendanceToday,
  EmployeeSummary,
  LatestPayslipPeriod,
  MyPresenceDashboard,
  PendingLeaves,
} from '../types'

export const dashboardApi = {
  attendanceToday: () =>
    unwrap<AttendanceToday>(
      presenceClient.GET('/presence/dashboard/attendance-today'),
    ),

  pendingLeaves: () =>
    unwrap<PendingLeaves>(
      presenceClient.GET('/presence/dashboard/pending-leaves'),
    ),

  mine: () =>
    unwrap<MyPresenceDashboard>(presenceClient.GET('/presence/dashboard/me')),

  employeeSummary: () =>
    unwrap<EmployeeSummary>(employeeClient.GET('/employees/summary')),

  latestPayslipPeriod: () =>
    unwrap<LatestPayslipPeriod | null>(
      employeeClient.GET('/payroll/payslips/me/latest-period'),
    ),
}
