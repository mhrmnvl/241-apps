<script setup lang="ts">
import { computed } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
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
  BILL_ADJUSTMENT_KIND_LABELS,
  BILL_STATUS_LABELS,
  BILL_STATUS_VARIANTS,
} from '@/features/finance/shared/config'
import {
  formatAccountingDate,
  formatRupiah,
} from '@/features/finance/shared/format'
import type { StudentBillItem } from '@/features/finance/shared/types'
import {
  classifyInstallmentSchedule,
  formatMyBillPeriod,
} from '../services/myFinanceService'
import MyBillDetailItemsTable from './MyBillDetailItemsTable.vue'

const props = defineProps<{
  open: boolean
  bill: StudentBillItem | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const scheduleStatus = computed(() =>
  props.bill ? classifyInstallmentSchedule(props.bill) : 'SETTLED',
)

const activeItems = computed(() =>
  (props.bill?.items ?? []).filter((item) => !item.isVoided),
)

const itemsById = computed(
  () => new Map((props.bill?.items ?? []).map((item) => [item.id, item])),
)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="my-bill-detail-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          Rincian Tagihan{{ bill ? ` ${bill.billNumber}` : '' }}
        </DialogTitle>
        <DialogDescription>
          Rincian komponen biaya, pembayaran, potongan, dan sisa tagihan.
        </DialogDescription>
      </DialogHeader>

      <DialogBody
        v-if="bill"
        class="space-y-4"
      >
        <dl
          class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
        >
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">No. Tagihan</dt>
            <dd class="font-medium tabular-nums">{{ bill.billNumber }}</dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Jenis / Periode</dt>
            <dd class="font-medium">{{ formatMyBillPeriod(bill) }}</dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">
              Terbit / Jatuh Tempo
            </dt>
            <dd class="font-medium tabular-nums">
              {{ formatAccountingDate(bill.issueDate) }} /
              {{ formatAccountingDate(bill.dueDate) }}
            </dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Jadwal</dt>
            <dd>
              <Badge
                :variant="
                  scheduleStatus === 'OVERDUE'
                    ? 'destructive'
                    : scheduleStatus === 'RUNNING'
                      ? 'info'
                      : 'secondary'
                "
              >
                {{
                  scheduleStatus === 'OVERDUE'
                    ? 'Menunggak'
                    : scheduleStatus === 'RUNNING'
                      ? 'Cicilan Berjalan'
                      : 'Selesai'
                }}
              </Badge>
            </dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Status</dt>
            <dd>
              <Badge :variant="BILL_STATUS_VARIANTS[bill.status]">
                {{ BILL_STATUS_LABELS[bill.status] }}
              </Badge>
            </dd>
          </div>
        </dl>

        <Alert
          v-if="bill.voidReason"
          variant="destructive"
        >
          <AlertDescription>
            Alasan Pembatalan: {{ bill.voidReason }}
          </AlertDescription>
        </Alert>

        <Alert v-if="bill.note">
          <AlertDescription>Catatan: {{ bill.note }}</AlertDescription>
        </Alert>

        <MyBillDetailItemsTable
          :bill="bill"
          :active-items="activeItems"
        />

        <div
          v-if="bill.adjustments.length > 0"
          class="space-y-1.5"
        >
          <p class="text-control font-medium text-muted-foreground">
            Riwayat Keringanan &amp; Penyesuaian
          </p>
          <div class="divide-y divide-border rounded-md border">
            <div
              v-for="adj in bill.adjustments"
              :key="adj.id"
              class="flex flex-wrap items-center justify-between gap-2 px-3 py-2 text-control"
            >
              <div>
                <span class="font-medium">
                  {{ BILL_ADJUSTMENT_KIND_LABELS[adj.kind] }}
                </span>
                <span class="text-muted-foreground">
                  ({{
                    itemsById.get(adj.billItemId)?.description ??
                    adj.billItemId
                  }})
                </span>
                <p class="text-muted-foreground">{{ adj.reason }}</p>
              </div>
              <span class="font-semibold tabular-nums">
                {{ formatRupiah(adj.amount) }}
              </span>
            </div>
          </div>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-end"
      >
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
