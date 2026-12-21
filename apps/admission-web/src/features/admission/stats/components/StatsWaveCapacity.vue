<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { RouterLink } from 'vue-router'
import type { WaveStatsDto } from '../types'

defineProps<{
  waves: WaveStatsDto[]
}>()

function percentOf(rate: number): number {
  return Math.min(100, Math.max(0, Math.round(rate * 100)))
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Kapasitas Gelombang</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <p
        v-if="waves.length === 0"
        class="text-control text-muted-foreground"
      >
        Belum ada data gelombang untuk filter yang dipilih.
      </p>
      <div
        v-for="wave in waves"
        :key="wave.id"
        class="space-y-1.5"
      >
        <div
          class="flex flex-wrap items-center justify-between gap-2 text-control"
        >
          <RouterLink
            :to="`/admin/applicants?wave=${wave.id}`"
            class="font-medium hover:underline"
          >
            {{ wave.name }} ({{ wave.code }})
          </RouterLink>
          <span class="text-xs text-muted-foreground">
            {{ wave.filled }} / {{ wave.quota }} terisi ·
            {{ wave.accepted }} diterima ({{ percentOf(wave.quotaFillRate) }}%)
          </span>
        </div>
        <div class="h-2.5 w-full overflow-hidden rounded-full bg-muted">
          <div
            class="h-full rounded-full transition-all"
            :class="
              percentOf(wave.quotaFillRate) >= 100
                ? 'bg-destructive'
                : 'bg-primary'
            "
            :style="{ width: `${percentOf(wave.quotaFillRate)}%` }"
          />
        </div>
      </div>
    </CardContent>
  </Card>
</template>
