<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'

defineProps<{
  isPending: boolean
  totalSavingsLiability: number
}>()
</script>

<template>
  <Card
    gap="none"
    class="shrink-0"
    data-testid="total-savings-liability-card"
  >
    <CardHeader standard>
      <CardTitle size="md">Total Kewajiban Tabungan Santri</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <Skeleton
        v-if="isPending"
        class="h-8 w-44"
        data-testid="total-savings-liability-skeleton"
      />
      <p
        v-else
        class="text-2xl font-semibold text-foreground tabular-nums"
      >
        {{ formatRupiah(totalSavingsLiability) }}
      </p>
      <p class="mt-1 text-control text-muted-foreground">
        Akumulasi saldo aktif seluruh rekening tabungan santri pada pos Tabungan
        (akun 2101).
      </p>
    </CardContent>
  </Card>
</template>
