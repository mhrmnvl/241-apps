<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { ActionTrail } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  BILL_STATUS_LABELS,
  BILL_STATUS_VARIANTS,
  PAYER_KIND_LABELS,
} from '../../shared/config'
import type { StudentBillItem } from '../../shared/types'

const props = defineProps<{
  bill: StudentBillItem
  canVoid: boolean
}>()

const billTypeLabel = computed(() => {
  if (props.bill.isOpeningBalance) return 'Saldo Awal Piutang'
  if (props.bill.feePackageId) {
    return props.bill.maxInstallmentSemesters
      ? `Paket PPDB (Maks. ${props.bill.maxInstallmentSemesters} semester)`
      : 'Paket PPDB'
  }
  return 'Tagihan Reguler'
})
</script>

<template>
  <dl
    data-testid="bill-summary"
    class="flex shrink-0 flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">No. Tagihan</dt>
      <dd class="font-medium tabular-nums">{{ bill.billNumber }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Pembayar</dt>
      <dd class="font-medium">
        {{ bill.payerNameSnapshot }} ({{ bill.payerCodeSnapshot }}) ·
        {{ PAYER_KIND_LABELS[bill.payerKind] }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Jenis</dt>
      <dd class="font-medium">{{ billTypeLabel }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Terbit / Jatuh Tempo</dt>
      <dd class="font-medium tabular-nums">
        {{ formatDate(bill.issueDate) }} /
        {{ formatDate(bill.dueDate) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Total Tagihan</dt>
      <dd class="font-medium tabular-nums">
        {{ formatRupiah(bill.totalAmount) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Dibayar</dt>
      <dd class="font-medium tabular-nums">
        {{ formatRupiah(bill.paidAmount) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Sisa Tagihan</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(bill.remainingAmount) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Status</dt>
      <dd>
        <Badge :variant="BILL_STATUS_VARIANTS[bill.status]">
          {{ BILL_STATUS_LABELS[bill.status] }}
        </Badge>
      </dd>
    </div>
  </dl>

  <ActionTrail
    :actions="[
      ['Diterbitkan', bill.createdByName, bill.createdAt],
      ['Dibatalkan', bill.voidedByName, bill.voidedAt],
    ]"
  />

  <p
    v-if="canVoid && bill.status !== 'VOIDED' && bill.paidAmount > 0"
    class="shrink-0 text-control text-muted-foreground"
    data-testid="void-bill-blocked-hint"
  >
    Tagihan tidak dapat dibatalkan karena sudah memiliki pembayaran.
  </p>

  <Alert
    v-if="bill.voidReason"
    variant="destructive"
    class="shrink-0"
  >
    <AlertDescription
      >Alasan Pembatalan: {{ bill.voidReason }}</AlertDescription
    >
  </Alert>

  <Alert
    v-if="bill.note"
    class="shrink-0"
  >
    <AlertDescription>Catatan: {{ bill.note }}</AlertDescription>
  </Alert>
</template>
