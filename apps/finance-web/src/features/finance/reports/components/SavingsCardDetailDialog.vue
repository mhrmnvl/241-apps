<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { reportsService } from '../services/reportsService'
import SavingsCardTransactionsTable from './SavingsCardTransactionsTable.vue'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{
  open: boolean
  userId: string | null
  asOfDate?: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const cardQuery = useQuery({
  queryKey: queryKeys.reportsSavingsCard(
    computed(() => props.userId),
    computed(() => props.asOfDate),
  ),
  queryFn: () =>
    reportsService.getSavingsCard(props.userId ?? '', {
      ...(props.asOfDate && { asOfDate: props.asOfDate }),
    }),
  enabled: computed(() => props.open && Boolean(props.userId)),
})

const card = computed(() => cardQuery.data.value ?? null)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="savings-card-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          Kartu Tabungan Siswa{{
            card?.studentName ? `: ${card.studentName}` : ''
          }}
        </DialogTitle>
        <DialogDescription>
          Mutasi setoran, penarikan, dan saldo tabungan siswa per tanggal
          laporan.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="cardQuery.isPending.value"
          class="space-y-3"
        >
          <Skeleton class="h-16 w-full" />
          <Skeleton class="h-40 w-full" />
        </div>

        <Alert
          v-else-if="cardQuery.isError.value || !card"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat kartu tabungan siswa</AlertTitle>
          <AlertDescription
            class="flex flex-wrap items-center justify-between gap-2"
          >
            <span>Terjadi gangguan saat mengambil kartu tabungan siswa.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void cardQuery.refetch()"
            >
              <RefreshCw aria-hidden="true" />
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <template v-else>
          <dl
            class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
          >
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Siswa</dt>
              <dd class="font-medium">
                {{ card.studentName ?? card.userId }}
                <span
                  v-if="card.nis"
                  class="tabular-nums"
                >
                  ({{ card.nis }})
                </span>
                <span v-if="card.gradeName"> · {{ card.gradeName }}</span>
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Status</dt>
              <dd>
                <Badge :variant="card.isActive ? 'success' : 'secondary'">
                  {{ card.isActive ? 'Aktif' : 'Nonaktif' }}
                </Badge>
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Total Setoran</dt>
              <dd class="font-medium text-success tabular-nums">
                {{ formatRupiah(card.totalDeposits) }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">
                Total Penarikan
              </dt>
              <dd class="font-medium text-destructive tabular-nums">
                {{ formatRupiah(card.totalWithdrawals) }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Saldo Akhir</dt>
              <dd class="font-semibold tabular-nums">
                {{ formatRupiah(card.currentBalance) }}
              </dd>
            </div>
          </dl>

          <Empty
            v-if="card.transactions.length === 0"
            class="border"
          >
            <EmptyHeader>
              <EmptyTitle>Belum ada mutasi tabungan</EmptyTitle>
              <EmptyDescription>
                Belum ada setoran atau penarikan yang tercatat hingga tanggal
                {{ formatDate(card.asOfDate) }}.
              </EmptyDescription>
            </EmptyHeader>
          </Empty>

          <SavingsCardTransactionsTable
            v-else
            :transactions="card.transactions"
          />
        </template>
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
