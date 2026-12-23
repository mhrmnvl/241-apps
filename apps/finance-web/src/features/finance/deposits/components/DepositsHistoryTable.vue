<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Check, Pencil, Printer, Send, X } from '@lucide/vue'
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
  CASHIER_DEPOSIT_STATUS_LABELS,
  CASHIER_DEPOSIT_STATUS_VARIANTS,
} from '../../shared/config'
import type { CashierDepositItem } from '../../shared/types'

defineProps<{
  deposits: CashierDepositItem[]
  canCreate: boolean
  canApprove: boolean
  submitPending: boolean
  receivePending: boolean
}>()

const emit = defineEmits<{
  print: [deposit: CashierDepositItem]
  edit: [deposit: CashierDepositItem]
  submit: [deposit: CashierDepositItem]
  receive: [deposit: CashierDepositItem]
  reject: [deposit: CashierDepositItem]
}>()
</script>

<template>
  <div class="overflow-x-auto rounded-md border">
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="px-3">No. Setoran</TableHead>
          <TableHead class="px-3">Tanggal Setor</TableHead>
          <TableHead class="px-3 text-right">Dokumen</TableHead>
          <TableHead class="px-3 text-right">Total Nominal</TableHead>
          <TableHead class="px-3">Catatan</TableHead>
          <TableHead class="px-3">Status</TableHead>
          <TableHead class="px-3 text-right">Aksi</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="deposit in deposits"
          :key="deposit.id"
        >
          <TableCell
            class="px-3 py-2 font-medium tabular-nums whitespace-nowrap"
          >
            {{ deposit.depositNumber }}
          </TableCell>
          <TableCell class="px-3 py-2 tabular-nums whitespace-nowrap">
            {{ formatDate(deposit.depositDate) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-right tabular-nums">
            {{ deposit.items.length }}
          </TableCell>
          <TableCell
            class="px-3 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
          >
            {{ formatRupiah(deposit.totalAmount) }}
          </TableCell>
          <TableCell class="px-3 py-2 text-control text-muted-foreground">
            {{ deposit.note || '-' }}
          </TableCell>
          <TableCell class="px-3 py-2">
            <Badge :variant="CASHIER_DEPOSIT_STATUS_VARIANTS[deposit.status]">
              {{ CASHIER_DEPOSIT_STATUS_LABELS[deposit.status] }}
            </Badge>
            <p
              v-if="deposit.status === 'REJECTED' && deposit.rejectionReason"
              class="mt-1 text-xs text-destructive"
            >
              {{ deposit.rejectionReason }}
            </p>
          </TableCell>
          <TableCell class="px-3 py-2 text-right">
            <div class="flex flex-wrap items-center justify-end gap-1.5">
              <Button
                type="button"
                variant="outline"
                size="sm"
                :data-testid="`print-deposit-button-${deposit.id}`"
                @click="emit('print', deposit)"
              >
                <Printer aria-hidden="true" />
                Pengantar
              </Button>
              <Button
                v-if="
                  canCreate &&
                  (deposit.status === 'DRAFT' || deposit.status === 'REJECTED')
                "
                type="button"
                variant="outline"
                size="sm"
                :data-testid="`edit-deposit-button-${deposit.id}`"
                @click="emit('edit', deposit)"
              >
                <Pencil aria-hidden="true" />
                Revisi
              </Button>
              <Button
                v-if="canCreate && deposit.status === 'DRAFT'"
                type="button"
                size="sm"
                :disabled="submitPending"
                :data-testid="`submit-deposit-button-${deposit.id}`"
                @click="emit('submit', deposit)"
              >
                <Send aria-hidden="true" />
                Ajukan
              </Button>
              <Button
                v-if="canApprove && deposit.status === 'SUBMITTED'"
                type="button"
                size="sm"
                :disabled="receivePending"
                :data-testid="`receive-deposit-button-${deposit.id}`"
                @click="emit('receive', deposit)"
              >
                <Check aria-hidden="true" />
                Terima
              </Button>
              <Button
                v-if="canApprove && deposit.status === 'SUBMITTED'"
                type="button"
                variant="destructive"
                size="sm"
                :data-testid="`reject-deposit-button-${deposit.id}`"
                @click="emit('reject', deposit)"
              >
                <X aria-hidden="true" />
                Tolak
              </Button>
            </div>
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
