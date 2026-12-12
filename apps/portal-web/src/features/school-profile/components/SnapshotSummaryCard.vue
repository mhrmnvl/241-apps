<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'

defineProps<{
  title: string
  emptyMessage: string
  sourceHint: string
  rows: readonly { label: string; value: string; tabular?: boolean }[] | null
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">{{ title }}</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2"
    >
      <p
        v-if="!rows"
        class="text-xs text-muted-foreground"
      >
        {{ emptyMessage }}
      </p>
      <dl
        v-else
        class="space-y-1.5 text-xs"
      >
        <div
          v-for="row in rows"
          :key="row.label"
          class="flex justify-between gap-2"
        >
          <dt class="text-muted-foreground">{{ row.label }}</dt>
          <dd
            class="text-right font-medium"
            :class="{ 'tabular-nums': row.tabular }"
          >
            {{ row.value }}
          </dd>
        </div>
      </dl>
      <p class="text-xs text-muted-foreground">{{ sourceHint }}</p>
    </CardContent>
  </Card>
</template>
