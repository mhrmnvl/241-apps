import { blankToUndefined } from '@/shared/format'
import type {
  ApprovalDecision,
  ApproveActionInput,
  CreateWorkflowInput,
} from '../types'

export const WORKFLOW_TARGET_ENTITY = 'InventoryLoan'

export interface WorkflowStepDraft {
  approverRoleCode: string
  isMandatory: boolean
}

export interface WorkflowDraft {
  name: string
  description: string
  steps: WorkflowStepDraft[]
}

export function validateWorkflowDraft(draft: WorkflowDraft): string {
  if (draft.name.trim().length === 0) return 'Nama alur wajib diisi.'
  if (draft.steps.length === 0) return 'Alur membutuhkan minimal satu tahap.'
  if (draft.steps.some((step) => step.approverRoleCode.trim().length === 0)) {
    return 'Setiap tahap harus menyebutkan kode role penyetuju.'
  }
  if (draft.steps[0]?.isMandatory === false) {
    return 'Tahap pertama tidak bisa opsional, tidak ada penyetuju sebelumnya yang memutuskannya.'
  }
  let seenOptional = false
  for (const step of draft.steps) {
    if (!step.isMandatory) {
      seenOptional = true
    } else if (seenOptional) {
      return 'Tahap wajib tidak boleh diletakkan setelah tahap opsional.'
    }
  }
  return ''
}

export function buildCreateWorkflowInput(
  draft: WorkflowDraft,
): CreateWorkflowInput {
  return {
    name: draft.name.trim(),
    targetEntity: WORKFLOW_TARGET_ENTITY,
    description: blankToUndefined(draft.description),
    steps: draft.steps.map((step, index) => ({
      stepSequence: index + 1,
      approverRoleCode: step.approverRoleCode.trim().toUpperCase(),
      isMandatory: step.isMandatory,
    })),
  }
}

export function buildApprovalActionInput(params: {
  action: ApprovalDecision
  note: string
  forwardToNextApprover: boolean
  canChooseToForward: boolean
}): ApproveActionInput {
  const payload: ApproveActionInput = {
    action: params.action,
    note: blankToUndefined(params.note),
  }
  if (params.action === 'APPROVE' && params.canChooseToForward) {
    payload.forwardToNextApprover = params.forwardToNextApprover
  }
  return payload
}
