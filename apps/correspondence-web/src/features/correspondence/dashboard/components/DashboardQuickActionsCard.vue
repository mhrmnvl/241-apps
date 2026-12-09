<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { ArrowRight } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { DashboardQuickAction } from '../types'

defineProps<{
  actions: readonly DashboardQuickAction[]
}>()
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
    data-testid="dashboard-quick-actions"
  >
    <CardHeader standard>
      <CardTitle size="md">Akses Cepat</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2"
    >
      <RouterLink
        v-for="action in actions"
        :key="action.key"
        :to="action.to"
        class="flex items-center justify-between gap-3 rounded-md border border-border p-3 transition-colors hover:bg-muted/40"
      >
        <div class="min-w-0 space-y-0.5">
          <p class="text-control font-medium text-foreground">
            {{ action.label }}
          </p>
          <p class="text-control text-muted-foreground">
            {{ action.description }}
          </p>
        </div>
        <ArrowRight
          class="size-4 shrink-0 text-muted-foreground"
          aria-hidden="true"
        />
      </RouterLink>
    </CardContent>
  </Card>
</template>
