import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import {
  extractFinanceError,
  extractFinanceErrorCode,
  extractOverBudgetDetails,
  type OverBudgetDetails,
} from '../../shared/format'
import type {
  CreateCashTransactionPayload,
  UpdateCashTransactionPayload,
} from '../../shared/types'
import { transactionsService } from '../services/transactionsService'
import { useTransactionMutations } from './useTransactionMutations'

export function useTransactionFormPage() {
  const route = useRoute()
  const router = useRouter()
  const { hasPermission } = useAuthSession()
  const { createMutation, updateMutation } = useTransactionMutations()

  const canSubmit = computed(() => hasPermission('finance-transactions.submit'))
  const canApprove = computed(() =>
    hasPermission('finance-transactions.approve'),
  )
  const txId = computed(() =>
    typeof route.params.id === 'string' && route.params.id.length > 0
      ? route.params.id
      : null,
  )
  const isEdit = computed(() => Boolean(txId.value))

  const cashAccountsQuery = useQuery({
    queryKey: ['finance', 'cash-accounts'],
    queryFn: () => accountsService.listCashAccounts(),
  })
  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
  })
  const transactionQuery = useQuery({
    queryKey: computed(() => ['finance', 'transactions', 'detail', txId.value]),
    queryFn: () => transactionsService.getById(txId.value!),
    enabled: isEdit,
  })

  const editingTx = computed(() => transactionQuery.data.value ?? null)
  const cashAccounts = computed(() => cashAccountsQuery.data.value ?? [])
  const funds = computed(() => fundsQuery.data.value ?? [])

  useBreadcrumbs(() => {
    if (!isEdit.value || !editingTx.value) return undefined
    return [
      { title: 'Kas & Bank', href: '#' },
      { title: 'Kas Harian', href: '/transactions' },
      { title: editingTx.value.documentNumber },
      { title: 'Ubah' },
    ]
  })

  const isEditable = computed(
    () =>
      !editingTx.value ||
      editingTx.value.status === 'DRAFT' ||
      editingTx.value.status === 'REJECTED',
  )
  const showForm = computed(
    () =>
      !isEdit.value ||
      (!transactionQuery.isPending.value &&
        !transactionQuery.isError.value &&
        editingTx.value !== null &&
        isEditable.value),
  )

  const formError = ref<string | null>(null)
  const overBudgetRequired = ref(false)
  const overBudgetCreateState = ref<{
    payload: CreateCashTransactionPayload
    proofFile: File | null
    details: OverBudgetDetails
  } | null>(null)

  const overBudgetCategoriesQuery = useQuery({
    queryKey: computed(() => [
      'finance',
      'categories',
      overBudgetCreateState.value?.payload.fundId ?? '',
    ]),
    queryFn: () =>
      fundsService.listCategories(
        overBudgetCreateState.value?.payload.fundId ?? '',
      ),
    enabled: computed(() =>
      Boolean(overBudgetCreateState.value?.payload.fundId),
    ),
  })

  const fundsById = computed(
    () => new Map(funds.value.map((item) => [item.id, item])),
  )
  const overBudgetFundName = computed(() => {
    const fundId = overBudgetCreateState.value?.payload.fundId
    return fundId ? (fundsById.value.get(fundId)?.name ?? null) : null
  })
  const overBudgetCategoryName = computed(() => {
    const categoryId = overBudgetCreateState.value?.payload.categoryId
    if (!categoryId) return null
    return (
      overBudgetCategoriesQuery.data.value?.find((c) => c.id === categoryId)
        ?.name ?? null
    )
  })
  const isSubmitting = computed(
    () => createMutation.isPending.value || updateMutation.isPending.value,
  )

  function goBack() {
    void router.push({ name: 'finance-transactions' })
  }

  async function handleCreate(payload: {
    data: CreateCashTransactionPayload
    proofFile: File | null
  }) {
    formError.value = null
    try {
      await createMutation.mutateAsync({
        payload: payload.data,
        proofFile: payload.proofFile,
      })
      overBudgetRequired.value = false
      overBudgetCreateState.value = null
      await router.push({ name: 'finance-transactions' })
    } catch (error: unknown) {
      if (
        extractFinanceErrorCode(error) === 'OVER_BUDGET_CONFIRMATION_REQUIRED'
      ) {
        overBudgetRequired.value = true
        overBudgetCreateState.value = {
          payload: payload.data,
          proofFile: payload.proofFile,
          details: extractOverBudgetDetails(error, payload.data.amount),
        }
      } else {
        overBudgetRequired.value = false
        overBudgetCreateState.value = null
      }
      formError.value = extractFinanceError(
        error,
        'Gagal menyimpan transaksi kas.',
      )
    }
  }

  async function handleConfirmOverBudgetCreate() {
    const pending = overBudgetCreateState.value
    if (!pending) return
    formError.value = null
    try {
      await createMutation.mutateAsync({
        payload: { ...pending.payload, confirmOverBudget: true },
        proofFile: pending.proofFile,
      })
      overBudgetCreateState.value = null
      overBudgetRequired.value = false
      await router.push({ name: 'finance-transactions' })
    } catch (error: unknown) {
      overBudgetCreateState.value = null
      formError.value = extractFinanceError(
        error,
        'Gagal menyimpan transaksi kas.',
      )
    }
  }

  async function handleUpdate(payload: {
    id: string
    data: UpdateCashTransactionPayload
    proofFile: File | null
  }) {
    formError.value = null
    try {
      await updateMutation.mutateAsync({
        id: payload.id,
        payload: payload.data,
        proofFile: payload.proofFile,
      })
      await router.push({ name: 'finance-transactions' })
    } catch (error: unknown) {
      formError.value = extractFinanceError(
        error,
        'Gagal memperbarui transaksi kas.',
      )
    }
  }

  return {
    canSubmit,
    canApprove,
    isEdit,
    transactionQuery,
    editingTx,
    cashAccounts,
    funds,
    isEditable,
    showForm,
    formError,
    overBudgetRequired,
    overBudgetCreateState,
    overBudgetFundName,
    overBudgetCategoryName,
    createMutation,
    isSubmitting,
    goBack,
    handleCreate,
    handleConfirmOverBudgetCreate,
    handleUpdate,
  }
}
