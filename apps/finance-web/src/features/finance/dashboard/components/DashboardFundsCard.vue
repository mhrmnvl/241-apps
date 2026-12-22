<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Wallet } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { FUND_KIND_LABELS, RESTRICTION_LABELS } from '../../shared/config'
import type { DashboardFund } from '../../shared/types'

defineProps<{
  funds: DashboardFund[]
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Saldo Kas per Pos</CardTitle>
      <span class="text-control text-muted-foreground tabular-nums">
        {{ funds.length }} pos
      </span>
    </CardHeader>
    <CardContent variant="standard">
      <Empty
        v-if="funds.length === 0"
        class="border"
      >
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Wallet aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada pos dana</EmptyTitle>
          <EmptyDescription>
            Buat pos dana operasional di Pengaturan Pos &amp; Kategori untuk
            mengelompokkan saldo kas.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <ul
        v-else
        class="divide-y divide-border"
      >
        <li
          v-for="fund in funds"
          :key="fund.id"
          class="flex items-center justify-between gap-3 py-2 first:pt-0 last:pb-0"
        >
          <div class="min-w-0">
            <div class="flex flex-wrap items-center gap-1.5">
              <span class="truncate font-medium text-foreground">
                {{ fund.name }}
              </span>
              <Badge
                :variant="
                  fund.restriction === 'RESTRICTED' ? 'warning' : 'info'
                "
              >
                {{ RESTRICTION_LABELS[fund.restriction] }}
              </Badge>
              <Badge
                v-if="fund.kind === 'SAVINGS'"
                variant="secondary"
              >
                {{ FUND_KIND_LABELS[fund.kind] }}
              </Badge>
            </div>
            <p class="text-control text-muted-foreground tabular-nums">
              {{ fund.code }}
            </p>
          </div>
          <span class="shrink-0 font-semibold text-foreground tabular-nums">
            {{ formatRupiah(fund.cashBalance) }}
          </span>
        </li>
      </ul>
    </CardContent>
  </Card>
</template>
