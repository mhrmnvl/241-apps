import type { components } from '@mts241alikhlash/portal-api'

type Schemas = components['schemas']

export type EmployeeMessageAdmin = Schemas['EmployeeMessageAdminDto']
export type MessageEmployee = Schemas['MessageEmployeeDto']
export type CreateEmployeeMessageBody = Schemas['CreateEmployeeMessageRequest']
export type UpdateEmployeeMessageBody = Schemas['UpdateEmployeeMessageRequest']
