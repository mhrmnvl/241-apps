<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Label } from '@mts241alikhlash/ui/label'
import type { TransferConfirmationLineItem } from '../../shared/types'

defineProps<{
  items: readonly TransferConfirmationLineItem[]
  amountMap: Record<string, number>
  totalApproved: number
  submitting?: boolean
}>()

const emit = defineEmits<{
  updateAmount: [payload: { billItemId: string; amount: number }]
}>()
</script>

<template>
  <div class="space-y-2">
    <div class="flex items-center justify-between gap-2">
      <Label>Alokasi Pembayaran Tagihan</Label>
      <span class="text-control font-semibold tabular-nums">
        Total Diposting: {{ formatRupiah(totalApproved) }}
      </span>
    </div>

    <div class="space-y-2 rounded-md border p-2">
      <div
        v-for="line in items"
        :key="line.id"
        class="flex flex-wrap items-center justify-between gap-3 rounded border bg-card px-3 py-2"
      >
        <div class="min-w-0 flex-1">
          <p class="text-control font-medium text-foreground">
            {{ line.billItemDescription }}
          </p>
          <p class="text-xs text-muted-foreground tabular-nums">
            {{ line.billNumber }}
          </p>
        </div>
        <div class="w-40 shrink-0">
          <FormattedNumberInput
            :model-value="amountMap[line.billItemId] ?? 0"
            prefix="Rp "
            thousands
            numeric
            :disabled="submitting"
            @update:model-value="
              (val) =>
                emit('updateAmount', {
                  billItemId: line.billItemId,
                  amount: Number(val) || 0,
                })
            "
          />
        </div>
      </div>
    </div>
  </div>
</template>
