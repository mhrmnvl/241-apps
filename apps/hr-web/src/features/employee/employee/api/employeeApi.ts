import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { hrClient, unwrap, unwrapBlob, unwrapPage } from '@/shared/api/clients'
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
    unwrapPage<Employee>(hrClient.GET('/employees', { params: { query } })),

  listAll: (query?: Omit<EmployeeQueryParams, 'page' | 'limit'>) =>
    fetchAllPages<Employee>((page, limit) =>
      employeeApi.list({ ...query, page, limit }),
    ),

  create: (body: CreateEmployeeInput) =>
    unwrap<Employee>(hrClient.POST('/employees', { body })),

  update: (id: string, body: UpdateEmployeeInput) =>
    unwrap<Employee>(
      hrClient.PATCH('/employees/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: async (id: string) => {
    const res = await hrClient.DELETE('/employees/{id}', {
      params: { path: { id } },
    })
    if (!res.response.ok) {
      await unwrap(Promise.resolve(res))
    }
  },

  toggleActive: (id: string, isActive: boolean) =>
    unwrap(
      hrClient.PATCH('/employees/{id}/toggle-active', {
        params: { path: { id }, query: { isActive } },
      }),
    ),

  exportExcel: (query?: EmployeeExportParams) =>
    unwrapBlob(
      hrClient.GET('/employees/export', {
        params: { query },
        parseAs: 'blob',
      }),
    ),

  downloadTemplate: () =>
    unwrapBlob(
      hrClient.GET('/employees/import-template', {
        parseAs: 'blob',
      }),
    ),

  bulkImport: (file: File) =>
    unwrap<BulkImportResult>(
      hrClient.POST('/employees/bulk-import', {
        ...uploadFormData(file),
      }),
    ),

  resolveBulkImport: (conflicts: ResolveBulkImportConflict[]) =>
    unwrap<ResolveBulkImportResult>(
      hrClient.POST('/employees/bulk-import/resolve', {
        body: { conflicts },
      }),
    ),

  createPosition: (employeeId: string, body: CreateEmployeePositionInput) =>
    unwrap<EmployeePosition>(
      hrClient.POST('/employee-positions', {
        params: { query: { employeeId } },
        body,
      }),
    ),

  deletePosition: async (employeeId: string, positionLinkId: string) => {
    const res = await hrClient.DELETE('/employee-positions/{id}', {
      params: { path: { id: positionLinkId }, query: { employeeId } },
    })
    if (!res.response.ok) {
      await unwrap(Promise.resolve(res))
    }
  },
}
