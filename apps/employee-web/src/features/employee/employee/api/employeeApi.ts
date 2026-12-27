import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import {
  employeeClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  BulkImportResult,
  CreateEmployeeInput,
  CreateEmployeePositionInput,
  Employee,
  EmployeeExportParams,
  EmployeePosition,
  EmployeeQueryParams,
  ResolveBulkImportConflict,
  ResolveBulkImportResult,
  UpdateEmployeeInput,
} from '../types'

export const employeeApi = {
  list: (query?: EmployeeQueryParams) =>
    unwrapPage<Employee>(
      employeeClient.GET('/employees', { params: { query } }),
    ),

  listAll: (query?: Omit<EmployeeQueryParams, 'page' | 'limit'>) =>
    fetchAllPages<Employee>((page, limit) =>
      employeeApi.list({ ...query, page, limit }),
    ),

  create: (body: CreateEmployeeInput) =>
    unwrap<Employee>(employeeClient.POST('/employees', { body })),

  update: (id: string, body: UpdateEmployeeInput) =>
    unwrap<Employee>(
      employeeClient.PATCH('/employees/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: async (id: string) => {
    const res = await employeeClient.DELETE('/employees/{id}', {
      params: { path: { id } },
    })
    if (!res.response.ok) {
      await unwrap(Promise.resolve(res))
    }
  },

  toggleActive: (id: string, isActive: boolean) =>
    unwrap(
      employeeClient.PATCH('/employees/{id}/toggle-active', {
        params: { path: { id }, query: { isActive } },
      }),
    ),

  exportExcel: (query?: EmployeeExportParams) =>
    unwrapBlob(
      employeeClient.GET('/employees/export', {
        params: { query },
        parseAs: 'blob',
      }),
    ),

  downloadTemplate: () =>
    unwrapBlob(
      employeeClient.GET('/employees/import-template', {
        parseAs: 'blob',
      }),
    ),

  bulkImport: (file: File) =>
    unwrap<BulkImportResult>(
      employeeClient.POST('/employees/bulk-import', {
        ...uploadFormData(file),
      }),
    ),

  resolveBulkImport: (conflicts: ResolveBulkImportConflict[]) =>
    unwrap<ResolveBulkImportResult>(
      employeeClient.POST('/employees/bulk-import/resolve', {
        body: { conflicts },
      }),
    ),

  listPositions: (employeeId: string) =>
    unwrap<EmployeePosition[]>(
      employeeClient.GET('/employee-positions', {
        params: { query: { employeeId } },
      }),
    ),

  removePosition: async (employeeId: string, id: string) => {
    const res = await employeeClient.DELETE('/employee-positions/{id}', {
      params: { path: { id }, query: { employeeId } },
    })
    if (!res.response.ok) {
      await unwrap(Promise.resolve(res))
    }
  },

  createPosition: (employeeId: string, body: CreateEmployeePositionInput) =>
    unwrap<EmployeePosition>(
      employeeClient.POST('/employee-positions', {
        params: { query: { employeeId } },
        body,
      }),
    ),
}
