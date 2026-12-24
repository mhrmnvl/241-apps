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
import { usePrintReport } from '../../shared/composables/usePrintReport'
import { depositsService } from '../services/depositsService'
import DepositSlipPrintContent from './DepositSlipPrintContent.vue'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{
  open: boolean
  depositId: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const { printReport } = usePrintReport()

const detailQuery = useQuery({
  queryKey: queryKeys.depositsDetail(computed(() => props.depositId)),
  queryFn: () => depositsService.getById(props.depositId!),
  enabled: computed(() => props.open && Boolean(props.depositId)),
})

const detail = computed(() => detailQuery.data.value ?? null)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="deposit-slip-print-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader
        standard
        class="no-print"
      >
        <DialogTitle>
          Pengantar Setoran Kasir{{
            detail ? ` (${detail.deposit.depositNumber})` : ''
          }}
        </DialogTitle>
        <DialogDescription>
          Berita acara penyerahan uang tunai dari staf TU Keuangan ke Bendahara.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="detailQuery.isPending.value"
          class="space-y-3"
        >
          <Skeleton class="h-16 w-full" />
          <Skeleton class="h-32 w-full" />
        </div>

        <Alert
          v-else-if="detailQuery.isError.value || !detail"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data setoran</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Data setoran kasir tidak ditemukan atau gagal diambil.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void detailQuery.refetch()"
            >
              <RefreshCw aria-hidden="true" />
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DepositSlipPrintContent
          v-else
          :detail="detail"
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
          :disabled="!detail"
          data-testid="print-deposit-slip-trigger"
          @click="printReport"
        >
          <Printer aria-hidden="true" />
          Cetak
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
