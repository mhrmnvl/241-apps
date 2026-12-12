import type { components } from '@mts241alikhlash/inventory-api'

type Schemas = components['schemas']

export type ApprovalWorkflow = Schemas['ApprovalWorkflowDto']
export type ApprovalStep = Schemas['ApprovalStepDto']
export type CreateWorkflowInput = Schemas['CreateWorkflowInput']
export type CreateWorkflowStepInput = Schemas['CreateWorkflowStepInput']
export type PendingApproval = Schemas['PendingApprovalDto']
export type ApprovalDecision = Schemas['ApprovalDecision']
export type ApproveActionInput = Schemas['ApproveActionInput']
export type ApprovalProcessResult = Schemas['ApprovalProcessResultDto']
export type ApprovalLog = Schemas['ApprovalLogDto']
