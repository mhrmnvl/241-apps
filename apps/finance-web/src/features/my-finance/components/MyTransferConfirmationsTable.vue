<script setup lang="ts">
import { Download } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import {
  TRANSFER_CONFIRMATION_STATUS_LABELS,
  TRANSFER_CONFIRMATION_STATUS_VARIANTS,
} from '@/features/finance/shared/config'
import {
  formatAccountingDate,
  formatRupiah,
} from '@/features/finance/shared/format'
import type { TransferConfirmationItem } from '@/features/finance/shared/types'

defineProps<{
  transferConfirmations: TransferConfirmationItem[]
  totalPages: number
}>()

const page = defineModel<number>('page', { required: true })

const emit = defineEmits<{
  downloadProof: [item: TransferConfirmationItem]
}>()
</script>

<template>
  <div class="space-y-4">
    <div class="overflow-x-auto rounded-md border">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead class="px-3">No. Konfirmasi</TableHead>
            <TableHead class="px-3">Tanggal</TableHead>
            <TableHead class="px-3">Rekening Tujuan</TableHead>
            <TableHead class="px-3">Rincian Tagihan</TableHead>
            <TableHead class="px-3 text-right">Nominal</TableHead>
            <TableHead class="px-3">Status</TableHead>
            <TableHead class="px-3 text-right">Bukti</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow
            v-for="item in transferConfirmations"
            :key="item.id"
          >
            <TableCell
              class="px-3 py-2 font-medium tabular-nums whitespace-nowrap"
            >
              {{ item.confirmationNumber }}
            </TableCell>
            <TableCell class="px-3 py-2 tabular-nums whitespace-nowrap">
              {{ formatAccountingDate(item.transferDate) }}
            </TableCell>
            <TableCell class="px-3 py-2">
              <div>{{ item.targetBankName || item.targetCashAccountName }}</div>
              <div
                v-if="item.targetAccountNumber"
                class="text-xs text-muted-foreground tabular-nums"
              >
                {{ item.targetAccountNumber }}
              </div>
            </TableCell>
            <TableCell class="px-3 py-2">
              <div
                v-for="line in item.items"
                :key="line.id"
                class="text-xs"
              >
                {{ line.billItemDescription }} ({{ formatRupiah(line.amount) }})
              </div>
            </TableCell>
            <TableCell
              class="px-3 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
            >
              {{ formatRupiah(item.amount) }}
            </TableCell>
            <TableCell class="px-3 py-2">
              <Badge
                :variant="TRANSFER_CONFIRMATION_STATUS_VARIANTS[item.status]"
              >
                {{ TRANSFER_CONFIRMATION_STATUS_LABELS[item.status] }}
              </Badge>
              <p
                v-if="
                  item.status === 'APPROVED' && item.studentPaymentReceiptNumber
                "
                class="mt-1 text-xs text-muted-foreground tabular-nums"
              >
                Kuitansi: {{ item.studentPaymentReceiptNumber }}
              </p>
              <p
                v-if="item.status === 'REJECTED' && item.rejectionReason"
                class="mt-1 text-xs text-destructive"
              >
                Alasan: {{ item.rejectionReason }}
              </p>
            </TableCell>
            <TableCell class="px-3 py-2 text-right">
              <Button
                type="button"
                variant="outline"
                size="sm"
                :data-testid="`my-transfer-proof-button-${item.id}`"
                @click="emit('downloadProof', item)"
              >
                <Download aria-hidden="true" />
                Unduh Bukti
              </Button>
            </TableCell>
          </TableRow>
        </TableBody>
      </Table>
    </div>

    <div
      v-if="totalPages > 1"
      class="flex items-center justify-between gap-2 text-control text-muted-foreground"
    >
      <span>Halaman {{ page }} dari {{ totalPages }}</span>
      <div class="flex items-center gap-2">
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="page <= 1"
          @click="page -= 1"
        >
          Sebelumnya
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="page >= totalPages"
          @click="page += 1"
        >
          Berikutnya
        </Button>
      </div>
    </div>
  </div>
</template>
