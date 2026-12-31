import type { PublishingFeature } from '@/features/publishing'
import { employeeMessageApi } from './api/employeeMessageApi'
import type { CreateEmployeeMessageBody, EmployeeMessageAdmin } from './types'

export const EMPLOYEE_MESSAGE_KEY = ['portal', 'employee-messages'] as const
export const MESSAGE_EMPLOYEES_KEY = ['portal', 'message-employees'] as const

export const employeeMessageFeature: PublishingFeature<
  EmployeeMessageAdmin,
  CreateEmployeeMessageBody
> = {
  api: employeeMessageApi,
  queryKey: EMPLOYEE_MESSAGE_KEY,
  noun: 'Pesan',
  permission: 'portal-employee-messages',
  listRoute: 'admin-employee-messages',
  newRoute: 'admin-employee-message-new',
  editRoute: 'admin-employee-message-edit',
}
