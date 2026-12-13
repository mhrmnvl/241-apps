<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'

defineProps<{
  totals: {
    registered: number
    notStarted: number
    inProgress: number
    finished: number
  }
  attentionTotal: number
}>()
</script>

<template>
  <Card
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <CardTitle size="md">Ringkasan</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <dl class="grid grid-cols-2 gap-x-4 gap-y-2 sm:grid-cols-5">
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Terdaftar</dt>
          <dd class="text-xl font-semibold">{{ totals.registered }}</dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Belum Mulai</dt>
          <dd class="text-xl font-semibold">{{ totals.notStarted }}</dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Mengerjakan</dt>
          <dd class="text-xl font-semibold">{{ totals.inProgress }}</dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Selesai</dt>
          <dd class="text-xl font-semibold">{{ totals.finished }}</dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Perlu Tindakan</dt>
          <dd
            :class="[
              'text-xl font-semibold',
              attentionTotal > 0 && 'text-destructive',
            ]"
          >
            {{ attentionTotal }}
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
