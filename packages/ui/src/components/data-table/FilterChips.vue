<script setup lang="ts">
import { X } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { ActiveFilter } from '../activeFilter'

defineProps<{ filters: ActiveFilter[] }>()

function named({ label, text }: ActiveFilter): string {
  return text ? `${label}: ${text}` : label
}
</script>

<template>
  <div
    v-if="filters.length"
    class="flex flex-wrap gap-1.5"
  >
    <Button
      v-for="filter in filters"
      :key="filter.label"
      type="button"
      variant="secondary"
      size="sm"
      class="max-w-full rounded-full"
      :aria-label="`Hapus filter ${named(filter)}`"
      @click="filter.clear"
    >
      <span class="truncate">{{ named(filter) }}</span>
      <X aria-hidden="true" />
    </Button>
  </div>
</template>
