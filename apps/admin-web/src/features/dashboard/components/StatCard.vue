<script setup lang="ts">
import type { Component } from 'vue'
import { RotateCw, TriangleAlert } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'

defineProps<{
  title: string
  icon: Component
  value: number | undefined
  isPending: boolean
  isError: boolean
  isFetching: boolean
  onRetry: () => void
}>()
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">{{ title }}</CardTitle>
      <component
        :is="icon"
        class="size-4 text-muted-foreground"
        aria-hidden="true"
      />
    </CardHeader>
    <CardContent variant="standard">
      <Skeleton
        v-if="isPending"
        class="h-8 w-20"
      />

      <div
        v-else-if="isError"
        class="flex items-center gap-2"
      >
        <TriangleAlert class="size-4 text-destructive" />
        <span class="text-sm text-muted-foreground">Tidak tersedia</span>
        <Button
          type="button"
          size="sm"
          variant="ghost"
          data-testid="stat-retry-button"
          aria-label="Muat ulang metrik"
          @click="onRetry"
        >
          <RotateCw class="size-3" />
        </Button>
      </div>

      <div
        v-else
        class="flex items-baseline gap-2"
      >
        <span class="text-3xl font-semibold tabular-nums">{{ value }}</span>
        <span
          v-if="isFetching"
          class="text-xs text-muted-foreground"
        >
          memuat ulang…
        </span>
      </div>
    </CardContent>
  </Card>
</template>
