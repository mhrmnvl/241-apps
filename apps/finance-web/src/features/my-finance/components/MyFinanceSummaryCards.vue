<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { MeFinanceSummary } from '@/features/finance/shared/types'

defineProps<{
  canReadBills: boolean
  canReadSavings: boolean
  summary: MeFinanceSummary | undefined
  summaryPending: boolean
  summaryError: boolean
  savingsBalance: number | null
  savingsPending: boolean
  savingsError: boolean
}>()
</script>

<template>
  <div
    v-if="
      (canReadBills && !summaryError && (summaryPending || summary)) ||
      (canReadSavings &&
        !savingsError &&
        (savingsPending || savingsBalance !== null))
    "
    class="grid shrink-0 gap-4 sm:grid-cols-2 xl:grid-cols-4"
  >
    <template
      v-if="canReadBills && !summaryError && (summaryPending || summary)"
    >
      <Card
        gap="none"
        data-testid="my-finance-total-remaining-card"
      >
        <CardHeader standard>
          <CardTitle size="md">Total Sisa Tagihan</CardTitle>
        </CardHeader>
        <CardContent variant="standard">
          <Skeleton
            v-if="summaryPending"
            class="h-8 w-36"
          />
          <p
            v-else
            class="text-2xl font-semibold text-foreground tabular-nums"
          >
            {{ formatRupiah(summary?.totalRemaining ?? 0) }}
          </p>
          <p class="mt-1 text-control text-muted-foreground">
            {{ summary?.unpaidBillCount ?? 0 }} tagihan belum lunas
          </p>
        </CardContent>
      </Card>

      <Card
        gap="none"
        data-testid="my-finance-running-installment-card"
      >
        <CardHeader standard>
          <CardTitle size="md">Sisa Cicilan Berjalan</CardTitle>
        </CardHeader>
        <CardContent variant="standard">
          <Skeleton
            v-if="summaryPending"
            class="h-8 w-36"
          />
          <p
            v-else
            class="text-2xl font-semibold text-foreground tabular-nums"
          >
            {{ formatRupiah(summary?.runningInstallmentRemaining ?? 0) }}
          </p>
          <p class="mt-1 text-control text-muted-foreground">
            Tagihan atau cicilan yang belum melewati jatuh tempo.
          </p>
        </CardContent>
      </Card>

      <Card
        gap="none"
        data-testid="my-finance-overdue-card"
      >
        <CardHeader standard>
          <CardTitle size="md">Menunggak</CardTitle>
        </CardHeader>
        <CardContent variant="standard">
          <Skeleton
            v-if="summaryPending"
            class="h-8 w-36"
          />
          <p
            v-else
            class="text-2xl font-semibold tabular-nums"
            :class="
              (summary?.overdueAmount ?? 0) > 0
                ? 'text-destructive'
                : 'text-foreground'
            "
          >
            {{ formatRupiah(summary?.overdueAmount ?? 0) }}
          </p>
          <p class="mt-1 text-control text-muted-foreground">
            Tagihan yang telah melewati tanggal jatuh tempo.
          </p>
        </CardContent>
      </Card>
    </template>

    <Card
      v-if="
        canReadSavings &&
        !savingsError &&
        (savingsPending || savingsBalance !== null)
      "
      gap="none"
      data-testid="my-finance-savings-card"
    >
      <CardHeader standard>
        <CardTitle size="md">Saldo Tabungan Saya</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <Skeleton
          v-if="savingsPending && savingsBalance === null"
          class="h-8 w-36"
        />
        <p
          v-else-if="savingsBalance !== null"
          class="text-2xl font-semibold text-foreground tabular-nums"
        >
          {{ formatRupiah(savingsBalance) }}
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Saldo aktif tabungan santri saat ini.
        </p>
      </CardContent>
    </Card>
  </div>
</template>
