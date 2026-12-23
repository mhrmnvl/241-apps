<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watchEffect } from 'vue'
import { AlertTriangle } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  AdmissionPaymentIntegrationItem,
  CashAccountItem,
  PostAdmissionPaymentsPayload,
} from '../../shared/types'
import AdmissionPostingCard from './AdmissionPostingCard.vue'
import AdmissionQueueTable from './AdmissionQueueTable.vue'

const props = defineProps<{
  payments: AdmissionPaymentIntegrationItem[]
  cashAccounts: CashAccountItem[]
  isTruncated?: boolean
  isPending: boolean
  isError: boolean
  canPost: boolean
  posting: boolean
}>()

const emit = defineEmits<{
  refresh: []
  post: [payload: PostAdmissionPaymentsPayload]
}>()

const cashAccountId = ref('')
const transactionDate = ref(todayWib())
const selectedIds = ref<string[]>([])

const activeCashAccounts = computed(() =>
  props.cashAccounts.filter((item) => item.isActive),
)

const cashAccountOptions = computed(() =>
  activeCashAccounts.value.map((item) => ({
    value: item.id,
    label: `${item.code} - ${item.name}`,
  })),
)

watchEffect(() => {
  if (!cashAccountId.value && activeCashAccounts.value.length > 0) {
    const preferred =
      activeCashAccounts.value.find((item) => item.isDefault) ??
      activeCashAccounts.value[0]
    if (preferred) {
      cashAccountId.value = preferred.id
    }
  }
})

function isPostable(item: AdmissionPaymentIntegrationItem): boolean {
  return (
    item.status === 'VERIFIED' && item.amount > 0 && !item.importedJournalId
  )
}

const postablePayments = computed(() => props.payments.filter(isPostable))

const hasMismatchItems = computed(() =>
  props.payments.some((item) => item.statusMismatch),
)

const selectedPayments = computed(() => {
  const chosen = new Set(selectedIds.value)
  return postablePayments.value.filter((item) => chosen.has(item.paymentId))
})

const selectedTotal = computed(() =>
  selectedPayments.value.reduce((acc, item) => acc + item.amount, 0),
)

const allPostableSelected = computed(
  () =>
    postablePayments.value.length > 0 &&
    selectedPayments.value.length === postablePayments.value.length,
)

const canSubmit = computed(
  () =>
    props.canPost &&
    !props.posting &&
    selectedPayments.value.length > 0 &&
    Boolean(cashAccountId.value) &&
    Boolean(transactionDate.value),
)

function toggleOne(paymentId: string, checked: boolean) {
  const next = new Set(selectedIds.value)
  if (checked) {
    next.add(paymentId)
  } else {
    next.delete(paymentId)
  }
  selectedIds.value = Array.from(next)
}

function toggleAll(checked: boolean) {
  selectedIds.value = checked
    ? postablePayments.value.map((item) => item.paymentId)
    : []
}

function handlePost() {
  if (!canSubmit.value) return
  emit('post', {
    paymentIds: selectedPayments.value.map((item) => item.paymentId),
    cashAccountId: cashAccountId.value,
    transactionDate: transactionDate.value,
  })
}

defineExpose({
  clearSelection() {
    selectedIds.value = []
  },
})
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="hasMismatchItems"
      variant="destructive"
      role="alert"
    >
      <AlertTriangle aria-hidden="true" />
      <AlertTitle>Perubahan Status PPDB Terdeteksi</AlertTitle>
      <AlertDescription>
        Terdapat pembayaran PPDB yang sudah diposting ke jurnal namun statusnya
        berubah setelah posting. Buat jurnal balik manual bila perlu membatalkan
        pencatatan kasnya.
      </AlertDescription>
    </Alert>

    <Alert
      v-if="isTruncated"
      data-testid="admission-queue-truncated-alert"
    >
      <AlertTriangle aria-hidden="true" />
      <AlertTitle>Batas Tampilan Antrean Tercapai</AlertTitle>
      <AlertDescription>
        Antrean menampilkan hingga 500 pembayaran PPDB terbaru. Posting item
        yang ada untuk melihat antrean berikutnya.
      </AlertDescription>
    </Alert>

    <AdmissionPostingCard
      v-model:cash-account-id="cashAccountId"
      v-model:transaction-date="transactionDate"
      :cash-account-options="cashAccountOptions"
      :selected-count="selectedPayments.length"
      :selected-total="selectedTotal"
      :is-pending="isPending"
      :can-post="canPost"
      :posting="posting"
      :can-submit="canSubmit"
      @refresh="emit('refresh')"
      @post="handlePost"
    />

    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat antrean pembayaran PPDB</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Data pembayaran dari layanan PPDB belum berhasil diambil.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('refresh')"
        >
          Coba Lagi
        </Button>
      </AlertDescription>
    </Alert>

    <AdmissionQueueTable
      v-else
      :payments="payments"
      :selected-ids="selectedIds"
      :all-postable-selected="allPostableSelected"
      :has-postable="postablePayments.length > 0"
      :is-pending="isPending"
      :can-post="canPost"
      :posting="posting"
      @toggle-all="toggleAll"
      @toggle-one="toggleOne"
    />
  </div>
</template>
