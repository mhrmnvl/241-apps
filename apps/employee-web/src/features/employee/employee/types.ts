import type { components } from '@mts241alikhlash/employee-api'
import type { AddressSavePayload } from '@mts241alikhlash/platform/address'

type Schemas = components['schemas']

export type Employee = Schemas['EmployeeDto']
export type EmployeeUser = Schemas['EmployeeUserDto']
export type EmployeeProfile = Schemas['EmployeeProfileRefDto']
export type EmployeePosition = Schemas['EmployeePositionDto']
export type EmploymentTypeOption = Schemas['EmploymentTypeDto']
export type PositionCategoryRef = Schemas['PositionCategoryDto']
export type CreateEmployeeInput = Schemas['CreateEmployeeInput']
export type UpdateEmployeeInput = Schemas['UpdateEmployeeInput']
export type CreateEmployeePositionInput = Schemas['CreateEmployeePositionInput']
export type BulkImportEmployeeRow = Schemas['BulkImportEmployeeRowDto']
export type BulkImportRowResult = Schemas['BulkImportEmployeeRowResultDto']
export type BulkImportResult = Schemas['BulkImportEmployeesResponseDto']
export type ResolveBulkImportConflict = Schemas['ResolveBulkImportConflictDto']
export type ResolveBulkImportResult = Schemas['ResolveBulkImportResponseDto']

export interface EmployeeQueryParams {
  page?: number
  limit?: number
  search?: string
  employmentTypeId?: string
  academicYearId?: string
  positionCategoryId?: string
  isActive?: boolean
}

export interface EmployeeExportParams {
  search?: string
  employmentTypeId?: string
  isActive?: boolean
}

export interface EmployeePositionInput {
  positionId: string
  hireDate: string
  isPrimary: boolean
}

export interface CreateEmployeeWithRelationsInput {
  core: CreateEmployeeInput
  address?: AddressSavePayload | null
  positions?: EmployeePositionInput[]
}

export interface CreateEmployeeWithRelationsResult {
  success: boolean
  employeeId?: string
  userId?: string
  warnings: string[]
}

export type EmployeeStatusFilter = 'all' | 'active' | 'inactive'
