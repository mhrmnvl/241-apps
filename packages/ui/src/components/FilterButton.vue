<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{ count?: number }>()
</script>

<template>
  <Button
    data-slot="filter-button"
    type="button"
    variant="outline"
  >
    <Filter aria-hidden="true" />
    Filter
    <span
      v-if="count"
      class="flex h-4 min-w-4 items-center justify-center rounded-full bg-primary px-1 text-xs text-primary-foreground"
    >
      {{ count }}
      <span class="sr-only">aktif</span>
    </span>
  </Button>
</template>
