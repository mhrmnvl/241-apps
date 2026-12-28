<script setup lang="ts">
import type { HTMLAttributes } from 'vue'
import { cn } from '@mts241alikhlash/ui/utils'

const props = defineProps<{
  class?: HTMLAttributes['class']
}>()
</script>

<template>
  <thead
    data-slot="table-header"
    :class="
      cn(
        'bg-table-header [&_tr:hover]:bg-table-header [&_tr]:border-b',
        props.class,
      )
    "
  >
    <slot />
  </thead>
</template>
