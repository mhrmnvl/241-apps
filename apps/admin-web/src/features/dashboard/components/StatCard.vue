<script setup lang="ts">
import type { Component } from 'vue'
import { RotateCw, TriangleAlert } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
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
  <Card gap="none">
    <CardContent
      variant="standard"
      class="flex items-center justify-between gap-2"
    >
      <div class="min-w-0">
        <p class="text-[var(--text-label)] text-muted-foreground">
          {{ title }}
        </p>
        <Skeleton
          v-if="isPending"
          class="mt-0.5 h-6 w-16"
        />
        <div
          v-else-if="isError"
          role="alert"
          class="mt-0.5 flex items-center gap-2"
        >
          <TriangleAlert class="size-4 text-destructive" />
          <span class="text-muted-foreground">Tidak tersedia</span>
          <Button
            type="button"
            size="sm"
            variant="ghost"
            data-testid="stat-retry-button"
            :aria-label="`Muat ulang ${title}`"
            @click="onRetry"
          >
            <RotateCw class="size-3" />
          </Button>
        </div>
        <p
          v-else
          class="mt-0.5 truncate text-base font-semibold tabular-nums"
        >
          {{ value }}
          <span
            v-if="isFetching"
            class="text-control font-normal text-muted-foreground"
          >
            memuat ulang…
          </span>
        </p>
      </div>
      <div
        class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-primary"
        aria-hidden="true"
      >
        <component
          :is="icon"
          class="size-4"
        />
      </div>
    </CardContent>
  </Card>
</template>
