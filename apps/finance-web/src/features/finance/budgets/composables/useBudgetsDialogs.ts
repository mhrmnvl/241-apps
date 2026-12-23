import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import type {
  BudgetPlanItem,
  CreateBudgetPlanPayload,
  UpdateBudgetPlanPayload,
} from '../../shared/types'

interface BudgetsDialogDeps {
  createPlan: (payload: CreateBudgetPlanPayload) => Promise<BudgetPlanItem>
  updatePlan: (args: {
    id: string
    payload: UpdateBudgetPlanPayload
  }) => Promise<BudgetPlanItem>
  approvePlan: (id: string) => Promise<BudgetPlanItem>
  revisePlan: (id: string) => Promise<BudgetPlanItem>
  navigateToDetail: (id: string) => void
}

export function useBudgetsDialogs(deps: BudgetsDialogDeps) {
  const filterOpen = ref(false)
  const formOpen = ref(false)
  const editingPlan = ref<BudgetPlanItem | null>(null)
  const formError = ref<string | null>(null)
  const approveTarget = ref<BudgetPlanItem | null>(null)

  function openCreate() {
    editingPlan.value = null
    formError.value = null
    formOpen.value = true
  }

  function openEdit(plan: BudgetPlanItem) {
    editingPlan.value = plan
    formError.value = null
    formOpen.value = true
  }

  function openApprove(plan: BudgetPlanItem) {
    approveTarget.value = plan
  }

  async function handleCreate(payload: CreateBudgetPlanPayload) {
    formError.value = null
    try {
      await deps.createPlan(payload)
      formOpen.value = false
    } catch (error: unknown) {
      formError.value = readServiceError(
        error,
        'Gagal membuat rencana anggaran.',
      )
    }
  }

  async function handleUpdate(id: string, payload: UpdateBudgetPlanPayload) {
    formError.value = null
    try {
      await deps.updatePlan({ id, payload })
      formOpen.value = false
    } catch (error: unknown) {
      formError.value = readServiceError(
        error,
        'Gagal memperbarui rencana anggaran.',
      )
    }
  }

  async function handleConfirmApprove() {
    if (!approveTarget.value) return
    try {
      await deps.approvePlan(approveTarget.value.id)
      approveTarget.value = null
    } catch {
      return
    }
  }

  async function handleRevise(plan: BudgetPlanItem) {
    try {
      const revised = await deps.revisePlan(plan.id)
      if (revised?.id) deps.navigateToDetail(revised.id)
    } catch {
      return
    }
  }

  return {
    filterOpen,
    formOpen,
    editingPlan,
    formError,
    approveTarget,
    openCreate,
    openEdit,
    openApprove,
    handleCreate,
    handleUpdate,
    handleConfirmApprove,
    handleRevise,
  }
}
