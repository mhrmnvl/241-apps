<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { Printer, RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { usePrintReport } from '../composables/usePrintReport'
import type { PaymentReceiptItem } from '../types'
import ReceiptPrintContent from './ReceiptPrintContent.vue'
import { queryKeys } from '@/shared/queryKeys'

const props = withDefaults(
  defineProps<{
    open: boolean
    paymentId: string | null
    fetchReceipt: (id: string) => Promise<PaymentReceiptItem>
    queryKeyScope?: string
  }>(),
  {
    queryKeyScope: 'payments',
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const { printReport } = usePrintReport()

const receiptQuery = useQuery({
  queryKey: queryKeys.receipt(
    computed(() => props.queryKeyScope),
    computed(() => props.paymentId),
  ),
  queryFn: () => props.fetchReceipt(props.paymentId!),
  enabled: computed(() => props.open && Boolean(props.paymentId)),
})

const receipt = computed(() => receiptQuery.data.value ?? null)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="receipt-print-dialog"
    >
      <DialogHeader
        standard
        class="no-print"
      >
        <DialogTitle>
          Kuitansi Pembayaran{{ receipt ? ` (${receipt.receiptNumber})` : '' }}
        </DialogTitle>
        <DialogDescription>
          Pratinjau dan cetak kuitansi resmi pembayaran tagihan beserta sisa
          saldo tagihan.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="receiptQuery.isPending.value"
          class="space-y-3"
        >
          <Skeleton class="h-16 w-full" />
          <Skeleton class="h-32 w-full" />
        </div>

        <Alert
          v-else-if="receiptQuery.isError.value || !receipt"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat kuitansi pembayaran</AlertTitle>
          <AlertDescription
            class="flex flex-wrap items-center justify-between gap-2"
          >
            <span>Data kuitansi tidak ditemukan atau gagal diambil.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void receiptQuery.refetch()"
            >
              <RefreshCw aria-hidden="true" />
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <ReceiptPrintContent
          v-else
          :receipt="receipt"
        />
      </DialogBody>

      <DialogFooter
        standard
        class="no-print justify-between"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
        <Button
          type="button"
          :disabled="!receipt"
          data-testid="print-receipt-button"
          @click="printReport"
        >
          <Printer aria-hidden="true" />
          Cetak
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
