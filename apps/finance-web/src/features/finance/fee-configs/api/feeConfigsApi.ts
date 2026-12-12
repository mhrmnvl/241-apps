import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  CreateConcessionPayload,
  CreateFeePackagePayload,
  CreateFeeTypePayload,
  ListConcessionsQuery,
  ListFeePackagesQuery,
  ListFeeTypesQuery,
  UpdateConcessionPayload,
  UpdateFeePackagePayload,
  UpdateFeeTypePayload,
} from '../../shared/types'

export const feeConfigsApi = {
  listFeeTypes: (query?: ListFeeTypesQuery) =>
    unwrap(
      financeClient.GET('/finance-fee-configs/types', { params: { query } }),
    ),

  createFeeType: (body: CreateFeeTypePayload) =>
    unwrap(financeClient.POST('/finance-fee-configs/types', { body })),

  updateFeeType: (id: string, body: UpdateFeeTypePayload) =>
    unwrap(
      financeClient.PATCH('/finance-fee-configs/types/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  listFeePackages: (query?: ListFeePackagesQuery) =>
    unwrap(
      financeClient.GET('/finance-fee-configs/packages', { params: { query } }),
    ),

  createFeePackage: (body: CreateFeePackagePayload) =>
    unwrap(financeClient.POST('/finance-fee-configs/packages', { body })),

  updateFeePackage: (id: string, body: UpdateFeePackagePayload) =>
    unwrap(
      financeClient.PATCH('/finance-fee-configs/packages/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  listConcessions: (query?: ListConcessionsQuery) =>
    unwrap(
      financeClient.GET('/finance-fee-configs/concessions', {
        params: { query },
      }),
    ),

  createConcession: (body: CreateConcessionPayload) =>
    unwrap(financeClient.POST('/finance-fee-configs/concessions', { body })),

  updateConcession: (id: string, body: UpdateConcessionPayload) =>
    unwrap(
      financeClient.PATCH('/finance-fee-configs/concessions/{id}', {
        params: { path: { id } },
        body,
      }),
    ),
}
