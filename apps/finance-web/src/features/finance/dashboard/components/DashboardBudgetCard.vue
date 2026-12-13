<script setup lang="ts">
import { RouterLink } from 'vue-router'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { formatPercent } from '../../shared/format'

defineProps<{
  activeBudgetAbsorptionPercent: number | null | undefined
  overBudgetCategoriesCount: number | undefined
  canViewBudgets: boolean
}>()
</script>

<template>
  <Card
    gap="none"
    data-testid="dashboard-budget-card"
  >
    <CardHeader standard>
      <CardTitle size="md">Serapan Anggaran RAPBM</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <template
        v-if="
          activeBudgetAbsorptionPercent !== null &&
          activeBudgetAbsorptionPercent !== undefined
        "
      >
        <p class="text-2xl font-semibold text-foreground tabular-nums">
          {{ formatPercent(activeBudgetAbsorptionPercent) }}
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          <span
            class="font-medium"
            :class="
              (overBudgetCategoriesCount ?? 0) > 0
                ? 'text-destructive'
                : 'text-foreground'
            "
          >
            {{ overBudgetCategoriesCount ?? 0 }} kategori
          </span>
          pengeluaran melebihi pagu RAPBM aktif.
        </p>
      </template>

      <template v-else>
        <p class="text-lg font-semibold text-foreground">
          Belum ada RAPBM aktif
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Tetapkan dan setujui rencana RAPBM tahun ajaran berjalan untuk
          memantau serapan anggaran.
        </p>
      </template>

      <div
        v-if="canViewBudgets"
        class="mt-2"
      >
        <RouterLink
          to="/budgets"
          class="text-control font-medium text-primary hover:underline"
        >
          Kelola Anggaran RAPBM
        </RouterLink>
      </div>
    </CardContent>
  </Card>
</template>
