<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { CreditCard, MessageCircle, Printer } from '@lucide/vue'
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
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { usePrintReport } from '../../shared/composables/usePrintReport'
import type {
  StudentBillItem,
  StudentBillsReportQuery,
} from '../../shared/types'
import { buildArrearsWhatsAppUrl } from '../../shared/whatsapp'
import { reportsService } from '../services/reportsService'
import { buildStudentMonthlyMatrix } from '../utils/billingRecap'
import StudentBillsSummaryStrip from './StudentBillsSummaryStrip.vue'
import StudentBillsTable from './StudentBillsTable.vue'
import StudentMonthlyMatrix from './StudentMonthlyMatrix.vue'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{
  open: boolean
  userId: string | null
  filters?: StudentBillsReportQuery
  canPay?: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  pay: [
    payload: { payerUserId: string; payerKind: StudentBillItem['payerKind'] },
  ]
}>()

const { printReport } = usePrintReport()

const detailQuery = useQuery({
  queryKey: queryKeys.reportsStudentBills(
    computed(() => props.userId),
    computed(() => props.filters),
  ),
  queryFn: () =>
    reportsService.getStudentBills(props.userId ?? '', props.filters),
  enabled: computed(() => props.open && Boolean(props.userId)),
})

const detail = computed(() => detailQuery.data.value ?? null)

const monthlyMatrix = computed(() =>
  buildStudentMonthlyMatrix((detail.value?.bills ?? []).map((e) => e.bill)),
)

const whatsappUrl = computed(() => {
  if (!detail.value || detail.value.summary.totalRemaining <= 0) return null
  const openBills = detail.value.bills.filter(
    (entry) => entry.remainingAmount > 0 && entry.bill.status !== 'VOIDED',
  )
  return buildArrearsWhatsAppUrl({
    payerName: detail.value.payerInfo.name,
    payerCode: detail.value.payerInfo.payerCode,
    groupLabel:
      detail.value.payerInfo.gradeName ?? detail.value.payerInfo.waveName,
    openBillCount: openBills.length,
    overdueAmount: detail.value.summary.overdueAmount,
    totalRemaining: detail.value.summary.totalRemaining,
    items: openBills.map((entry) => ({
      label: entry.bill.billNumber,
      remainingAmount: entry.remainingAmount,
    })),
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="student-bills-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          Buku Pembantu Piutang{{ detail ? `: ${detail.payerInfo.name}` : '' }}
        </DialogTitle>
        <DialogDescription>
          Rincian seluruh tagihan dan status pembayaran pembayar yang dipilih.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="detailQuery.isPending.value"
          class="space-y-3"
        >
          <Skeleton class="h-16 w-full" />
          <Skeleton class="h-40 w-full" />
        </div>

        <ServiceUnavailable
          v-else-if="detailQuery.isError.value || !detail"
          subject="Rincian tagihan pembayar"
          message="Terjadi gangguan saat mengambil buku pembantu piutang."
          :retry="() => void detailQuery.refetch()"
          :is-retrying="detailQuery.isFetching.value"
        />

        <template v-else>
          <StudentBillsSummaryStrip :detail="detail" />

          <StudentMonthlyMatrix
            v-if="monthlyMatrix.hasMonthlyBills"
            :months="monthlyMatrix.months"
          />

          <Empty
            v-if="detail.bills.length === 0"
            class="border"
          >
            <EmptyHeader>
              <EmptyTitle>Belum ada tagihan</EmptyTitle>
              <EmptyDescription>
                Tidak ada tagihan yang tercatat pada filter saat ini.
              </EmptyDescription>
            </EmptyHeader>
          </Empty>

          <StudentBillsTable
            v-else
            :bills="detail.bills"
          />

          <p class="text-control text-muted-foreground tabular-nums">
            Total pembayaran terposting:
            {{ detail.paymentsSummary.postedCount }} kuitansi ({{
              formatRupiah(detail.paymentsSummary.totalPostedAmount)
            }})
          </p>
        </template>
      </DialogBody>

      <DialogFooter
        standard
        class="no-print justify-between"
      >
        <div class="flex flex-wrap items-center gap-2">
          <Button
            v-if="detail"
            type="button"
            variant="outline"
            data-testid="student-bills-print-button"
            @click="printReport"
          >
            <Printer aria-hidden="true" />
            Cetak Kartu
          </Button>
          <Button
            v-if="whatsappUrl"
            as="a"
            :href="whatsappUrl"
            target="_blank"
            rel="noopener noreferrer"
            variant="outline"
            data-testid="student-bills-wa-button"
          >
            <MessageCircle aria-hidden="true" />
            Kirim WA
          </Button>
          <Button
            v-if="canPay && detail && detail.summary.totalRemaining > 0"
            type="button"
            data-testid="student-bills-pay-button"
            @click="
              emit('pay', {
                payerUserId: detail.payerInfo.userId,
                payerKind: detail.payerInfo.payerKind,
              })
            "
          >
            <CreditCard aria-hidden="true" />
            Bayar
          </Button>
        </div>
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
