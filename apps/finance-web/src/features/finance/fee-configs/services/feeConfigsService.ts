import type {
  CreateConcessionPayload,
  CreateFeePackagePayload,
  CreateFeeTypePayload,
  FeePackageItem,
  FeeTypeItem,
  ListConcessionsQuery,
  ListFeePackagesQuery,
  ListFeeTypesQuery,
  StudentFeeConcessionItem,
  UpdateConcessionPayload,
  UpdateFeePackagePayload,
  UpdateFeeTypePayload,
} from '../../shared/types'
import { feeConfigsApi } from '../api/feeConfigsApi'

export const feeConfigsService = {
  async listFeeTypes(query?: ListFeeTypesQuery): Promise<FeeTypeItem[]> {
    return (await feeConfigsApi.listFeeTypes(query)) ?? []
  },

  createFeeType: (payload: CreateFeeTypePayload): Promise<FeeTypeItem> =>
    feeConfigsApi.createFeeType(payload),

  updateFeeType: (
    id: string,
    payload: UpdateFeeTypePayload,
  ): Promise<FeeTypeItem> => feeConfigsApi.updateFeeType(id, payload),

  async listFeePackages(
    query?: ListFeePackagesQuery,
  ): Promise<FeePackageItem[]> {
    return (await feeConfigsApi.listFeePackages(query)) ?? []
  },

  createFeePackage: (
    payload: CreateFeePackagePayload,
  ): Promise<FeePackageItem> => feeConfigsApi.createFeePackage(payload),

  updateFeePackage: (
    id: string,
    payload: UpdateFeePackagePayload,
  ): Promise<FeePackageItem> => feeConfigsApi.updateFeePackage(id, payload),

  async listConcessions(
    query?: ListConcessionsQuery,
  ): Promise<StudentFeeConcessionItem[]> {
    return (await feeConfigsApi.listConcessions(query)) ?? []
  },

  createConcession: (
    payload: CreateConcessionPayload,
  ): Promise<StudentFeeConcessionItem> =>
    feeConfigsApi.createConcession(payload),

  updateConcession: (
    id: string,
    payload: UpdateConcessionPayload,
  ): Promise<StudentFeeConcessionItem> =>
    feeConfigsApi.updateConcession(id, payload),
}
