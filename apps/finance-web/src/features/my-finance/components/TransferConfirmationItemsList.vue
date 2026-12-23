<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Label } from '@mts241alikhlash/ui/label'
import type { PayableTransferLine } from '../composables/useTransferConfirmationForm'

defineProps<{
  payableLines: PayableTransferLine[]
  selectedMap: Record<string, boolean>
  amountMap: Record<string, number>
  totalTransfer: number
  submitting?: boolean
}>()

const emit = defineEmits<{
  toggleItem: [billItemId: string, checked: boolean]
  updateAmount: [billItemId: string, amount: number]
}>()

function onToggleChange(billItemId: string, event: Event) {
  const target = event.target
  if (target instanceof HTMLInputElement) {
    emit('toggleItem', billItemId, target.checked)
  }
}

function onAmountChange(
  billItemId: string,
  value: string | number | null | undefined,
) {
  const numeric =
    typeof value === 'number' ? value : value == null ? 0 : Number(value)
  emit('updateAmount', billItemId, Number.isFinite(numeric) ? numeric : 0)
}
</script>

<template>
  <div class="space-y-2">
    <div class="flex items-center justify-between gap-2">
      <Label>Komponen Tagihan yang Dibayarkan</Label>
      <span class="text-control font-semibold tabular-nums">
        Total: {{ formatRupiah(totalTransfer) }}
      </span>
    </div>

    <div
      v-if="payableLines.length === 0"
      class="rounded-md border bg-muted/30 p-3 text-control text-muted-foreground"
    >
      Tidak ada tagihan aktif yang belum lunas.
    </div>

    <div
      v-else
      class="max-h-56 space-y-2 overflow-auto rounded-md border p-2"
    >
      <div
        v-for="line in payableLines"
        :key="line.billItemId"
        class="flex flex-wrap items-center justify-between gap-3 rounded border bg-card px-3 py-2"
      >
        <label class="flex min-w-0 flex-1 cursor-pointer items-start gap-2">
          <input
            :checked="Boolean(selectedMap[line.billItemId])"
            type="checkbox"
            class="mt-1 size-4 accent-primary"
            :data-testid="`transfer-item-checkbox-${line.billItemId}`"
            :disabled="submitting"
            @change="onToggleChange(line.billItemId, $event)"
          />
          <span class="min-w-0">
            <span class="block text-control font-medium text-foreground">
              {{ line.description }}
            </span>
            <span class="block text-xs text-muted-foreground tabular-nums">
              {{ line.billNumber }} · Sisa
              {{ formatRupiah(line.remainingAmount) }}
            </span>
          </span>
        </label>
        <div class="w-40 shrink-0">
          <FormattedNumberInput
            :model-value="amountMap[line.billItemId] ?? 0"
            prefix="Rp "
            thousands
            numeric
            :disabled="submitting || !selectedMap[line.billItemId]"
            :data-testid="`transfer-item-amount-${line.billItemId}`"
            @update:model-value="onAmountChange(line.billItemId, $event)"
          />
        </div>
      </div>
    </div>
  </div>
</template>
