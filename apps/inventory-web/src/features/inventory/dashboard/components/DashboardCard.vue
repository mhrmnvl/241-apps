<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'

defineProps<{
  title: string
  loading?: boolean
  error?: boolean
  empty?: boolean
  emptyText?: string
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">{{ title }}</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <Skeleton
        v-if="loading"
        data-testid="card-loading"
        class="h-16 w-full"
      />
      <p
        v-else-if="error"
        data-testid="card-error"
        class="text-sm text-destructive"
      >
        Gagal memuat data.
      </p>
      <p
        v-else-if="empty"
        data-testid="card-empty"
        class="text-sm text-muted-foreground"
      >
        {{ emptyText ?? 'Belum ada data.' }}
      </p>
      <slot v-else />
    </CardContent>
  </Card>
</template>
