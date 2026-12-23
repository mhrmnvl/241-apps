import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, type Ref } from 'vue'
import type {
  CreateCategoryPayload,
  CreateFundPayload,
  FundItem,
  TransactionCategoryItem,
  UpdateCategoryPayload,
  UpdateFundPayload,
} from '../../shared/types'

interface FundsDialogDeps {
  selectedFundId: Ref<string | null>
  createFund: (payload: CreateFundPayload) => Promise<FundItem>
  updateFund: (args: {
    id: string
    payload: UpdateFundPayload
  }) => Promise<FundItem>
  createCategory: (args: {
    fundId: string
    payload: CreateCategoryPayload
  }) => Promise<TransactionCategoryItem>
  updateCategory: (args: {
    fundId: string
    categoryId: string
    payload: UpdateCategoryPayload
  }) => Promise<TransactionCategoryItem>
}

export function useFundsDialogs(deps: FundsDialogDeps) {
  const fundDialogOpen = ref(false)
  const editingFund = ref<FundItem | null>(null)
  const fundFormError = ref<string | null>(null)

  const categoryDialogOpen = ref(false)
  const editingCategory = ref<TransactionCategoryItem | null>(null)
  const categoryFormError = ref<string | null>(null)

  function openCreateFund() {
    editingFund.value = null
    fundFormError.value = null
    fundDialogOpen.value = true
  }

  function openEditFund(fund: FundItem) {
    editingFund.value = fund
    fundFormError.value = null
    fundDialogOpen.value = true
  }

  async function handleCreateFund(payload: CreateFundPayload) {
    fundFormError.value = null
    try {
      await deps.createFund(payload)
      fundDialogOpen.value = false
    } catch (error: unknown) {
      fundFormError.value = readServiceError(error, 'Gagal menyimpan pos.')
    }
  }

  async function handleUpdateFund(payload: {
    id: string
    data: UpdateFundPayload
  }) {
    fundFormError.value = null
    try {
      await deps.updateFund({ id: payload.id, payload: payload.data })
      fundDialogOpen.value = false
    } catch (error: unknown) {
      fundFormError.value = readServiceError(error, 'Gagal memperbarui pos.')
    }
  }

  function openCreateCategory(fund: FundItem) {
    deps.selectedFundId.value = fund.id
    editingCategory.value = null
    categoryFormError.value = null
    categoryDialogOpen.value = true
  }

  function openEditCategory(category: TransactionCategoryItem) {
    editingCategory.value = category
    categoryFormError.value = null
    categoryDialogOpen.value = true
  }

  async function handleCreateCategory(payload: {
    fundId: string
    data: CreateCategoryPayload
  }) {
    categoryFormError.value = null
    try {
      await deps.createCategory({
        fundId: payload.fundId,
        payload: payload.data,
      })
      categoryDialogOpen.value = false
    } catch (error: unknown) {
      categoryFormError.value = readServiceError(
        error,
        'Gagal menyimpan kategori.',
      )
    }
  }

  async function handleUpdateCategory(payload: {
    fundId: string
    categoryId: string
    data: UpdateCategoryPayload
  }) {
    categoryFormError.value = null
    try {
      await deps.updateCategory({
        fundId: payload.fundId,
        categoryId: payload.categoryId,
        payload: payload.data,
      })
      categoryDialogOpen.value = false
    } catch (error: unknown) {
      categoryFormError.value = readServiceError(
        error,
        'Gagal memperbarui kategori.',
      )
    }
  }

  return {
    fundDialogOpen,
    editingFund,
    fundFormError,
    categoryDialogOpen,
    editingCategory,
    categoryFormError,
    openCreateFund,
    openEditFund,
    handleCreateFund,
    handleUpdateFund,
    openCreateCategory,
    openEditCategory,
    handleCreateCategory,
    handleUpdateCategory,
  }
}
