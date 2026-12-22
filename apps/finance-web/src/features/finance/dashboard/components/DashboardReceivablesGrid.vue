<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { ArrowRight } from '@lucide/vue'
import { RouterLink } from 'vue-router'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'

defineProps<{
  activeStudentReceivables: number
  alumniReceivables: number
  alumniReceivableCount: number
  overdueReceivables: number
  totalReceivables: number
  canViewReports: boolean
}>()
</script>

<template>
  <div class="grid shrink-0 gap-4 md:grid-cols-3">
    <Card
      gap="none"
      data-testid="dashboard-active-receivables-card"
    >
      <CardHeader standard>
        <CardTitle size="md">Tunggakan Santri Aktif &amp; PSB</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <p class="text-2xl font-semibold text-foreground tabular-nums">
          {{ formatRupiah(activeStudentReceivables) }}
        </p>
        <p class="mt-1 text-control text-muted-foreground">
          Sisa tagihan terbuka santri aktif dan pendaftar PSB.
        </p>
      </CardContent>
    </Card>

    <Card
      gap="none"
      data-testid="dashboard-alumni-receivables-card"
    >
      <CardHeader standard>
        <CardTitle size="md">Piutang Tunggakan Alumni</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <p
          class="text-2xl font-semibold tabular-nums"
          :class="
            alumniReceivables > 0 ? 'text-destructive' : 'text-foreground'
          "
        >
          {{ formatRupiah(alumniReceivables) }}
        </p>
        <p class="mt-1 text-control text-muted-foreground tabular-nums">
          {{ alumniReceivableCount }} alumni memiliki tunggakan terbuka.
        </p>
        <RouterLink
          v-if="canViewReports"
          :to="{
            path: '/reports/arrears',
            query: { studentStatus: 'GRADUATED' },
          }"
          class="mt-2 inline-flex items-center gap-1 text-control font-medium text-primary hover:underline"
        >
          Lihat rincian piutang alumni
          <ArrowRight
            class="size-3.5"
            aria-hidden="true"
          />
        </RouterLink>
      </CardContent>
    </Card>

    <Card
      gap="none"
      data-testid="dashboard-overdue-receivables-card"
    >
      <CardHeader standard>
        <CardTitle size="md">Piutang Jatuh Tempo</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <p
          class="text-2xl font-semibold tabular-nums"
          :class="
            overdueReceivables > 0 ? 'text-destructive' : 'text-foreground'
          "
        >
          {{ formatRupiah(overdueReceivables) }}
        </p>
        <p class="mt-1 text-control text-muted-foreground tabular-nums">
          Total seluruh piutang terbuka:
          {{ formatRupiah(totalReceivables) }}
        </p>
      </CardContent>
    </Card>
  </div>
</template>
