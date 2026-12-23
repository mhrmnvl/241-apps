<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import {
  CASHIER_DEPOSIT_SOURCE_SHORT_LABELS,
  CASHIER_DEPOSIT_SOURCE_VARIANTS,
} from '../../shared/config'
import type { UnremittedCashReceiptItem } from '../../shared/types'
import { receiptKey } from '../composables/useUnremittedSelection'
import { receiptDescription } from '../utils/receiptDescription'

defineProps<{
  unremitted: UnremittedCashReceiptItem[]
  loading: boolean
  error: boolean
  allSelected: boolean
  selectedKeys: Record<string, boolean>
}>()

const emit = defineEmits<{
  refetch: []
  toggleAll: [checked: boolean]
  toggleItem: [key: string, checked: boolean]
}>()

function onToggleAll(event: Event) {
  emit('toggleAll', (event.target as HTMLInputElement).checked)
}

function onToggleRow(key: string, event: Event) {
  emit('toggleItem', key, (event.target as HTMLInputElement).checked)
}
</script>

<template>
  <Alert
    v-if="error"
    variant="destructive"
    role="alert"
  >
    <AlertTitle>Gagal memuat penerimaan belum disetor</AlertTitle>
    <AlertDescription class="flex items-center justify-between gap-2">
      <span>Terjadi gangguan saat memuat penerimaan kas tunai.</span>
      <Button
        type="button"
        variant="outline"
        @click="emit('refetch')"
      >
        <RefreshCw aria-hidden="true" />
        Muat Ulang
      </Button>
    </AlertDescription>
  </Alert>

  <div
    v-else-if="loading && unremitted.length === 0"
    class="space-y-2"
  >
    <Skeleton class="h-12 w-full" />
    <Skeleton class="h-12 w-full" />
  </div>

  <div
    v-else-if="unremitted.length === 0"
    class="rounded-md border p-8 text-center text-control text-muted-foreground"
  >
    Semua penerimaan tunai sudah masuk ke daftar setoran.
  </div>

  <div
    v-else
    class="overflow-x-auto rounded-md border"
  >
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="w-10 px-3">
            <input
              type="checkbox"
              class="size-4 accent-primary"
              :checked="allSelected"
              aria-label="Pilih semua penerimaan"
              @change="onToggleAll"
            />
          </TableHead>
          <TableHead class="px-3">Sumber</TableHead>
          <TableHead class="px-3">No. Dokumen</TableHead>
          <TableHead class="px-3">Tanggal</TableHead>
          <TableHead class="px-3">Pembayar / Keterangan</TableHead>
          <TableHead class="px-3">Akun Kas</TableHead>
          <TableHead class="px-3 text-right">Nominal</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="item in unremitted"
          :key="receiptKey(item)"
        >
          <TableCell class="px-3 py-2">
            <input
              type="checkbox"
              class="size-4 accent-primary"
              :checked="Boolean(selectedKeys[receiptKey(item)])"
              :data-testid="`unremitted-checkbox-${receiptKey(item)}`"
              @change="onToggleRow(receiptKey(item), $event)"
            />
          </TableCell>
          <TableCell class="px-3 py-2 whitespace-nowrap">
            <Badge :variant="CASHIER_DEPOSIT_SOURCE_VARIANTS[item.sourceType]">
              {{ CASHIER_DEPOSIT_SOURCE_SHORT_LABELS[item.sourceType] }}
            </Badge>
          </TableCell>
          <TableCell
            class="px-3 py-2 font-medium tabular-nums whitespace-nowrap"
          >
            {{ item.documentNumber }}
          </TableCell>
          <TableCell class="px-3 py-2 tabular-nums whitespace-nowrap">
            {{ formatDate(item.transactionDate) }}
          </TableCell>
          <TableCell class="px-3 py-2">
            <div class="font-medium">
              {{ item.counterpartyName || receiptDescription(item) }}
            </div>
            <div
              v-if="item.counterpartyCode"
              class="text-xs text-muted-foreground tabular-nums"
            >
              {{ item.counterpartyCode }}
            </div>
            <div
              v-else-if="item.counterpartyName"
              class="text-xs text-muted-foreground"
            >
              {{ receiptDescription(item) }}
            </div>
          </TableCell>
          <TableCell class="px-3 py-2">
            {{ item.cashAccountName }}
          </TableCell>
          <TableCell
            class="px-3 py-2 text-right font-semibold tabular-nums whitespace-nowrap"
          >
            {{ formatRupiah(item.amount) }}
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
