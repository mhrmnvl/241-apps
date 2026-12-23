<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import {
  formatMonthYear,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import type { PostOpeningBalancePayload } from '../../shared/types'
import type { PeriodMonthRow } from './periodColumns'

const props = defineProps<{
  closeTarget: PeriodMonthRow | null
  closing: boolean
  pendingOpeningPayload: PostOpeningBalancePayload | null
  postingOpening: boolean
}>()

const emit = defineEmits<{
  'cancel-close': []
  'confirm-close': []
  'cancel-opening': []
  'confirm-opening': []
}>()

const pendingOpeningTotal = computed(
  () =>
    props.pendingOpeningPayload?.lines.reduce(
      (sum, line) => sum + (Number(line.debit) || 0),
      0,
    ) ?? 0,
)
</script>

<template>
  <ConfirmDialog
    :open="closeTarget !== null"
    :title="`Tutup Periode ${closeTarget ? formatMonthYear(closeTarget.year, closeTarget.month) : ''}?`"
    description="Transaksi kas, transfer, dan jurnal pada periode yang sudah ditutup tidak dapat ditambahkan atau diubah kecuali periode dibuka kembali."
    :confirm-label="closing ? 'Menutup...' : 'Tutup Periode'"
    :busy="closing"
    destructive
    data-testid="confirm-close-period"
    @update:open="(val) => val || emit('cancel-close')"
    @confirm="emit('confirm-close')"
  />

  <ConfirmDialog
    :open="pendingOpeningPayload !== null"
    title="Posting Saldo Awal?"
    :description="`Jurnal saldo awal tanggal ${pendingOpeningPayload?.entryDate ?? '-'} sebesar ${formatRupiah(pendingOpeningTotal)} akan diposting ke buku besar dan tidak dapat diubah atau dihapus langsung.`"
    :confirm-label="postingOpening ? 'Memposting...' : 'Posting'"
    :busy="postingOpening"
    data-testid="confirm-post-opening-balance"
    @update:open="(val) => val || emit('cancel-opening')"
    @confirm="emit('confirm-opening')"
  />
</template>
