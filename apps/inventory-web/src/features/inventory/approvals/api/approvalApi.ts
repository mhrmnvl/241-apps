import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { inventoryClient } from '@/shared/api/clients'
import type {
  ApprovalProcessResult,
  ApprovalWorkflow,
  ApproveActionInput,
  CreateWorkflowInput,
  PendingApproval,
} from '../types'

export const approvalApi = {
  listPending: (query: { page: number; limit: number }) =>
    unwrapPage<PendingApproval>(
      inventoryClient.GET('/inventory/approvals', { params: { query } }),
    ),

  processAction: (
    id: string,
    body: ApproveActionInput,
  ): Promise<ApprovalProcessResult> =>
    unwrap(
      inventoryClient.POST('/inventory/approvals/{id}/action', {
        params: { path: { id } },
        body,
      }),
    ),

  listWorkflows: (): Promise<ApprovalWorkflow[]> =>
    unwrap(inventoryClient.GET('/inventory/workflows')),

  createWorkflow: (body: CreateWorkflowInput): Promise<ApprovalWorkflow> =>
    unwrap(inventoryClient.POST('/inventory/workflows', { body })),
}
