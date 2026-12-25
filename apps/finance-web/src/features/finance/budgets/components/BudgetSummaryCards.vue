<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { ActionTrail } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  BUDGET_PLAN_STATUS_LABELS,
  BUDGET_PLAN_STATUS_VARIANTS,
} from '../../shared/config'
import { formatPercent } from '../../shared/format'
import type {
  BudgetPlanItem,
  BudgetRealizationResponse,
} from '../../shared/types'

defineProps<{
  plan: BudgetPlanItem
  realization: BudgetRealizationResponse
  academicYearName: string
}>()
</script>

<template>
  <dl
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Status</dt>
      <dd>
        <Badge :variant="BUDGET_PLAN_STATUS_VARIANTS[plan.status]">
          {{ BUDGET_PLAN_STATUS_LABELS[plan.status] }}
        </Badge>
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Versi</dt>
      <dd>
        <Badge variant="outline">Versi {{ plan.version }}</Badge>
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Tahun Ajaran</dt>
      <dd class="font-medium">{{ academicYearName }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Periode</dt>
      <dd class="font-medium tabular-nums">
        {{ formatDate(plan.startDate) }} -
        {{ formatDate(plan.endDate) }}
      </dd>
    </div>
  </dl>

  <ActionTrail
    :actions="[
      ['Disusun', plan.createdByName, plan.createdAt],
      ['Disetujui', plan.approvedByName, plan.approvedAt],
    ]"
  />

  <div
    class="grid gap-4 md:grid-cols-3"
    data-testid="budget-summary-cards"
  >
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Total Realisasi Pemasukan</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <p class="text-2xl font-semibold tabular-nums text-foreground">
          {{ formatRupiah(realization.totals.totalInflowRealized) }}
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Dianggarkan {{ formatRupiah(realization.totals.realizedInflow) }} dari
          target {{ formatRupiah(realization.totals.plannedInflow) }} ({{
            formatPercent(realization.totals.inflowRealizationPercent)
          }})
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Pemasukan non-pagu:
          {{ formatRupiah(realization.totals.unbudgetedInflow) }}
        </p>
      </CardContent>
    </Card>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Total Realisasi Pengeluaran</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <p class="text-2xl font-semibold tabular-nums text-foreground">
          {{ formatRupiah(realization.totals.totalOutflowRealized) }}
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Dianggarkan
          {{ formatRupiah(realization.totals.realizedOutflow) }} dari pagu
          {{ formatRupiah(realization.totals.plannedOutflow) }} ({{
            formatPercent(realization.totals.outflowAbsorptionPercent)
          }})
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Pengeluaran non-pagu:
          {{ formatRupiah(realization.totals.unbudgetedOutflow) }}
        </p>
      </CardContent>
    </Card>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Pos Melebihi Pagu &amp; Non-Pagu</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <p
          class="text-2xl font-semibold tabular-nums"
          :class="
            realization.totals.overBudgetCategoriesCount > 0
              ? 'text-destructive'
              : 'text-foreground'
          "
        >
          {{ realization.totals.overBudgetCategoriesCount }} kategori
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Pengeluaran non-pagu:
          {{ formatRupiah(realization.totals.unbudgetedOutflow) }}
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Pemasukan non-pagu:
          {{ formatRupiah(realization.totals.unbudgetedInflow) }}
        </p>
      </CardContent>
    </Card>
  </div>
</template>
