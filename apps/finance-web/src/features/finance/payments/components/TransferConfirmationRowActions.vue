<script setup lang="ts">
import { Check, Download, Printer, X } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { TransferConfirmationItem } from '../../shared/types'

defineProps<{
  item: TransferConfirmationItem
  canCreate: boolean
}>()

const emit = defineEmits<{
  downloadProof: [item: TransferConfirmationItem]
  approve: [item: TransferConfirmationItem]
  reject: [item: TransferConfirmationItem]
  printReceipt: [paymentId: string]
}>()
</script>

<template>
  <div class="flex flex-wrap items-center justify-end gap-1.5">
    <Button
      type="button"
      variant="outline"
      size="sm"
      :data-testid="`transfer-download-proof-${item.id}`"
      @click="emit('downloadProof', item)"
    >
      <Download aria-hidden="true" />
      Bukti
    </Button>
    <Button
      v-if="canCreate && item.status === 'PENDING'"
      type="button"
      size="sm"
      :data-testid="`transfer-approve-button-${item.id}`"
      @click="emit('approve', item)"
    >
      <Check aria-hidden="true" />
      Terima
    </Button>
    <Button
      v-if="canCreate && item.status === 'PENDING'"
      type="button"
      variant="destructive"
      size="sm"
      :data-testid="`transfer-reject-button-${item.id}`"
      @click="emit('reject', item)"
    >
      <X aria-hidden="true" />
      Tolak
    </Button>
    <Button
      v-if="item.status === 'APPROVED' && item.studentPaymentId"
      type="button"
      variant="outline"
      size="sm"
      @click="emit('printReceipt', item.studentPaymentId)"
    >
      <Printer aria-hidden="true" />
      Kuitansi
    </Button>
  </div>
</template>
