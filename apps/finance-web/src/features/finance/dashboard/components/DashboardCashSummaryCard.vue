<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Banknote, Landmark } from '@lucide/vue'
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
import { CASH_ACCOUNT_TYPE_LABELS } from '../../shared/config'
import type { DashboardCashAccount } from '../../shared/types'

defineProps<{
  cashAccounts: DashboardCashAccount[]
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Saldo per Akun Kas &amp; Bank</CardTitle>
      <span class="text-control text-muted-foreground tabular-nums">
        {{ cashAccounts.length }} akun
      </span>
    </CardHeader>
    <CardContent variant="standard">
      <Empty
        v-if="cashAccounts.length === 0"
        class="border"
      >
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Landmark aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada akun kas atau bank</EmptyTitle>
          <EmptyDescription>
            Tambahkan akun kas tunai atau rekening bank di menu Pengaturan untuk
            mulai mencatat saldo.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <ul
        v-else
        class="divide-y divide-border"
      >
        <li
          v-for="account in cashAccounts"
          :key="account.id"
          class="flex items-center justify-between gap-3 py-2 first:pt-0 last:pb-0"
        >
          <div class="flex min-w-0 items-center gap-2">
            <component
              :is="account.type === 'BANK' ? Landmark : Banknote"
              class="size-4 shrink-0 text-muted-foreground"
              aria-hidden="true"
            />
            <div class="min-w-0">
              <div class="flex flex-wrap items-center gap-1.5">
                <span class="truncate font-medium text-foreground">
                  {{ account.name }}
                </span>
                <Badge
                  v-if="account.isDefault"
                  variant="default"
                >
                  Utama
                </Badge>
                <Badge
                  v-if="!account.isActive"
                  variant="secondary"
                >
                  Nonaktif
                </Badge>
              </div>
              <p class="text-control text-muted-foreground tabular-nums">
                {{ account.code }} ·
                {{ CASH_ACCOUNT_TYPE_LABELS[account.type] }}
              </p>
            </div>
          </div>
          <span class="shrink-0 font-semibold text-foreground tabular-nums">
            {{ formatRupiah(account.balance) }}
          </span>
        </li>
      </ul>
    </CardContent>
  </Card>
</template>
