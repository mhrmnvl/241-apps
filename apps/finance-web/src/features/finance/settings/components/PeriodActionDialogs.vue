<script setup lang="ts">
import {
  formatMonthYear,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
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
  <AlertDialog
    :open="closeTarget !== null"
    @update:open="(val) => val || emit('cancel-close')"
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>
          Tutup Periode
          {{
            closeTarget
              ? formatMonthYear(closeTarget.year, closeTarget.month)
              : ''
          }}?
        </AlertDialogTitle>
        <AlertDialogDescription>
          Transaksi kas, transfer, dan jurnal pada periode yang sudah ditutup
          tidak dapat ditambahkan atau diubah kecuali periode dibuka kembali.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button
          type="button"
          variant="outline"
          :disabled="closing"
          @click="emit('cancel-close')"
        >
          Batal
        </Button>
        <Button
          type="button"
          variant="destructive"
          :disabled="closing"
          data-testid="confirm-close-period"
          @click="emit('confirm-close')"
        >
          {{ closing ? 'Menutup...' : 'Tutup Periode' }}
        </Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>

  <AlertDialog
    :open="pendingOpeningPayload !== null"
    @update:open="(val) => val || emit('cancel-opening')"
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Posting Saldo Awal?</AlertDialogTitle>
        <AlertDialogDescription>
          Jurnal saldo awal tanggal
          {{ pendingOpeningPayload?.entryDate ?? '-' }} sebesar
          {{ formatRupiah(pendingOpeningTotal) }} akan diposting ke buku besar
          dan tidak dapat diubah atau dihapus langsung.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button
          type="button"
          variant="outline"
          :disabled="postingOpening"
          @click="emit('cancel-opening')"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="postingOpening"
          data-testid="confirm-post-opening-balance"
          @click="emit('confirm-opening')"
        >
          {{ postingOpening ? 'Memposting...' : 'Posting' }}
        </Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
