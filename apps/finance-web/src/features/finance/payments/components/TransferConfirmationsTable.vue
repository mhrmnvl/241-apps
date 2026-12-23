<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Check, Download, Printer, X } from '@lucide/vue'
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
} from '../../shared/config'
import type { TransferConfirmationItem } from '../../shared/types'

defineProps<{
  items: readonly TransferConfirmationItem[]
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
  <div class="overflow-x-auto rounded-md border">
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="px-3">No. Konfirmasi</TableHead>
          <TableHead class="px-3">Tgl Transfer</TableHead>
          <TableHead class="px-3">Santri / Pendaftar</TableHead>
          <TableHead class="px-3">Rekening Tujuan</TableHead>
          <TableHead class="px-3">Rincian Tagihan</TableHead>
          <TableHead class="px-3 text-right">Nominal</TableHead>
          <TableHead class="px-3">Status</TableHead>
          <TableHead class="px-3 text-right">Aksi</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="item in items"
          :key="item.id"
        >
          <TableCell
            class="px-3 py-2 font-medium tabular-nums whitespace-nowrap"
          >
            {{ item.confirmationNumber }}
          </TableCell>
          <TableCell class="px-3 py-2 tabular-nums whitespace-nowrap">
            {{ formatDate(item.transferDate) }}
          </TableCell>
          <TableCell class="px-3 py-2">
            <div class="font-medium">{{ item.payerName || '-' }}</div>
            <div
              v-if="item.payerCode"
              class="text-xs text-muted-foreground tabular-nums"
            >
              {{ item.payerCode }}
            </div>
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
            <p
              v-if="item.note"
              class="mt-1 text-xs text-muted-foreground"
            >
              Catatan: {{ item.note }}
            </p>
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
              {{ item.studentPaymentReceiptNumber }}
            </p>
            <p
              v-if="item.status === 'REJECTED' && item.rejectionReason"
              class="mt-1 text-xs text-destructive"
            >
              {{ item.rejectionReason }}
            </p>
          </TableCell>
          <TableCell class="px-3 py-2 text-right">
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
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
