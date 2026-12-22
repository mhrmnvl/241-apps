<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import { type OverBudgetDetails } from '../../shared/format'

defineProps<{
  open: boolean
  documentNumber?: string | null
  fundName?: string | null
  categoryName?: string | null
  details: OverBudgetDetails | null
  submitting: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: []
}>()
</script>

<template>
  <AlertDialog
    :open="open"
    @update:open="(val) => emit('update:open', val)"
  >
    <AlertDialogContent>
      <div
        class="space-y-4"
        data-testid="over-budget-confirm-dialog"
      >
        <AlertDialogHeader>
          <AlertDialogTitle>Konfirmasi Melebihi Anggaran</AlertDialogTitle>
          <AlertDialogDescription>
            <span v-if="documentNumber">
              Transaksi {{ documentNumber }} melampaui pagu anggaran RAPBM yang
              aktif.
            </span>
            <span v-else>
              Transaksi ini melampaui pagu anggaran RAPBM yang aktif.
            </span>
            Tinjau rincian sebelum melanjutkan persetujuan.
          </AlertDialogDescription>
        </AlertDialogHeader>

        <div
          v-if="details"
          class="space-y-2 rounded-md border bg-muted/30 p-3 text-sm"
        >
          <div
            v-if="fundName || details.fundName"
            class="flex items-center justify-between gap-2"
          >
            <span class="text-muted-foreground">Pos Dana</span>
            <span class="font-medium text-foreground">
              {{ fundName ?? details.fundName }}
            </span>
          </div>
          <div
            v-if="categoryName || details.categoryName"
            class="flex items-center justify-between gap-2"
          >
            <span class="text-muted-foreground">Kategori</span>
            <span class="font-medium text-foreground">
              {{ categoryName ?? details.categoryName }}
            </span>
          </div>
          <div class="flex items-center justify-between gap-2">
            <span class="text-muted-foreground">Pagu RAPBM</span>
            <span class="tabular-nums">{{
              formatRupiah(details.planned)
            }}</span>
          </div>
          <div class="flex items-center justify-between gap-2">
            <span class="text-muted-foreground">Realisasi Sebelumnya</span>
            <span class="tabular-nums">
              {{ formatRupiah(details.realized) }}
            </span>
          </div>
          <div class="flex items-center justify-between gap-2">
            <span class="text-muted-foreground">Nominal Pengajuan</span>
            <span class="tabular-nums">
              {{ formatRupiah(details.requested) }}
            </span>
          </div>
          <div class="flex items-center justify-between gap-2">
            <span class="text-muted-foreground">Proyeksi Realisasi</span>
            <span class="tabular-nums font-medium">
              {{ formatRupiah(details.projected) }}
            </span>
          </div>
          <div class="flex items-center justify-between gap-2 border-t pt-2">
            <span class="font-medium text-destructive">Melebihi Pagu</span>
            <span class="font-semibold tabular-nums text-destructive">
              {{ formatRupiah(details.overage) }}
            </span>
          </div>
        </div>

        <AlertDialogFooter>
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="button"
            variant="destructive"
            :disabled="submitting"
            data-testid="confirm-over-budget-button"
            @click="emit('confirm')"
          >
            {{ submitting ? 'Memproses...' : 'Lanjutkan Tetap Setujui' }}
          </Button>
        </AlertDialogFooter>
      </div>
    </AlertDialogContent>
  </AlertDialog>
</template>
