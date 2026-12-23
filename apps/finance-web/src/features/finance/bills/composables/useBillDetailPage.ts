import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import type { AdjustBillPayload } from '../../shared/types'
import {
  createBillAdjustmentColumns,
  createBillItemColumns,
} from '../components/billDetailColumns'
import { useBillDetail } from './useBillDetail'

export function useBillDetailPage() {
  const route = useRoute()
  const router = useRouter()
  const { hasPermission } = useAuthSession()

  const canCreatePayment = computed(() =>
    hasPermission('finance-payments.create'),
  )
  const billId = computed(() => String(route.params.id ?? ''))
  const detail = useBillDetail(billId)

  useBreadcrumbs(() => {
    if (!detail.bill.value) return undefined
    return [
      { title: 'Tagihan & Tabungan', href: '#' },
      { title: 'Tagihan & Tunggakan', href: '/bills' },
      { title: detail.bill.value.billNumber },
    ]
  })

  const adjustDialogOpen = ref(false)
  const adjustItemId = ref<string | null>(null)
  const adjustError = ref<string | null>(null)
  const voidDialogOpen = ref(false)
  const voidError = ref<string | null>(null)

  const hasAdjustableItems = computed(() =>
    (detail.bill.value?.items ?? []).some(
      (item) => !item.isVoided && item.remainingAmount > 0,
    ),
  )
  const canPayBill = computed(
    () =>
      canCreatePayment.value &&
      detail.bill.value !== null &&
      (detail.bill.value.status === 'OPEN' ||
        detail.bill.value.status === 'PARTIAL') &&
      detail.bill.value.remainingAmount > 0,
  )
  const canShowAdjustAction = computed(
    () =>
      detail.canAdjust.value &&
      detail.bill.value !== null &&
      detail.bill.value.status !== 'VOIDED' &&
      hasAdjustableItems.value,
  )
  const canVoidBill = computed(
    () =>
      detail.canVoid.value &&
      detail.bill.value !== null &&
      detail.bill.value.status !== 'VOIDED' &&
      detail.bill.value.paidAmount === 0,
  )
  const itemsById = computed(
    () =>
      new Map((detail.bill.value?.items ?? []).map((item) => [item.id, item])),
  )

  function goBack() {
    void router.push('/bills')
  }

  function goPayBill() {
    if (!detail.bill.value) return
    void router.push({
      name: 'finance-payments-new',
      query: {
        payerUserId: detail.bill.value.payerUserId,
        payerKind: detail.bill.value.payerKind,
      },
    })
  }

  function openAdjust(itemId?: string) {
    adjustItemId.value = itemId ?? null
    adjustError.value = null
    adjustDialogOpen.value = true
  }

  function openVoid() {
    voidError.value = null
    voidDialogOpen.value = true
  }

  async function handleAdjust(payload: AdjustBillPayload) {
    if (!detail.bill.value) return
    adjustError.value = null
    try {
      await detail.adjustMutation.mutateAsync({
        id: detail.bill.value.id,
        payload,
      })
      adjustDialogOpen.value = false
    } catch (error: unknown) {
      adjustError.value = readServiceError(
        error,
        'Gagal menyimpan koreksi tagihan.',
      )
    }
  }

  async function handleVoid(payload: {
    voidReason: string
    reversalDate?: string
  }) {
    if (!detail.bill.value) return
    voidError.value = null
    try {
      await detail.voidMutation.mutateAsync({
        id: detail.bill.value.id,
        payload,
      })
      voidDialogOpen.value = false
    } catch (error: unknown) {
      voidError.value = readServiceError(error, 'Gagal membatalkan tagihan.')
    }
  }

  const itemColumns = computed(() =>
    createBillItemColumns({
      canAdjust: detail.canAdjust.value,
      isBillVoided: detail.bill.value?.status === 'VOIDED',
      onAdjust: openAdjust,
    }),
  )
  const adjustmentColumns = computed(() =>
    createBillAdjustmentColumns(itemsById.value),
  )

  return {
    detail,
    adjustDialogOpen,
    adjustItemId,
    adjustError,
    voidDialogOpen,
    voidError,
    canPayBill,
    canShowAdjustAction,
    canVoidBill,
    itemColumns,
    adjustmentColumns,
    goBack,
    goPayBill,
    openAdjust,
    openVoid,
    handleAdjust,
    handleVoid,
  }
}
