<script setup lang="ts">
import type { HTMLAttributes } from 'vue'
import { cn } from '@mts241alikhlash/ui/utils'

const props = defineProps<{
  class?: HTMLAttributes['class']
}>()
</script>

<template>
  <th
    data-slot="table-head"
    :class="
      cn(
        'text-table-header-foreground h-[calc(var(--control-h-sm,1.5rem)+0.5rem)] px-2 text-left align-middle font-medium border-r border-table-header-foreground/25 last:border-r-0 whitespace-nowrap [&:has([role=checkbox])]:pr-0 *:[[role=checkbox]]:translate-y-[2px] [&_[role=checkbox]]:border-table-header-foreground! [&_[role=checkbox]]:bg-card! [&_[role=checkbox]]:text-primary!',
        props.class,
      )
    "
  >
    <slot />
  </th>
</template>
