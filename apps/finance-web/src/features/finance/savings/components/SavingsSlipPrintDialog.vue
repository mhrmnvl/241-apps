<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { Printer } from '@lucide/vue'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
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
import { reportsService } from '../../reports/services/reportsService'
import { usePrintReport } from '../../shared/composables/usePrintReport'
import type { StudentSavingsTransactionItem } from '../../shared/types'
import SavingsSlipPrintContent from './SavingsSlipPrintContent.vue'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{
  open: boolean
  transaction: StudentSavingsTransactionItem | null
  studentName: string | null
  studentNis: string | null
  cashAccountName: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const { printReport } = usePrintReport()

const letterheadQuery = useQuery({
  queryKey: queryKeys.reportsLetterhead,
  queryFn: () => reportsService.getLetterhead(),
  staleTime: 5 * 60_000,
  enabled: computed(() => props.open),
})

const letterhead = computed(() => letterheadQuery.data.value ?? null)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="savings-slip-print-dialog"
    >
      <DialogHeader
        standard
        class="no-print"
      >
        <DialogTitle>
          Slip Tabungan Siswa{{
            transaction ? ` (${transaction.slipNumber})` : ''
          }}
        </DialogTitle>
        <DialogDescription>
          Pratinjau dan cetak bukti mutasi tabungan siswa resmi.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <ServiceUnavailable
          v-if="letterheadQuery.isError.value"
          class="no-print"
          subject="Kop slip"
          message="Slip di bawah ini belum memakai kop madrasah. Muat ulang dulu sebelum mencetak."
          :retry="() => void letterheadQuery.refetch()"
          :is-retrying="letterheadQuery.isFetching.value"
        />
        <SavingsSlipPrintContent
          v-if="transaction"
          :transaction="transaction"
          :letterhead="letterhead"
          :student-name="studentName"
          :student-nis="studentNis"
          :cash-account-name="cashAccountName"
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
          :disabled="!transaction || letterheadQuery.isPending.value"
          data-testid="print-savings-slip-button"
          @click="printReport"
        >
          <Printer aria-hidden="true" />
          Cetak
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
