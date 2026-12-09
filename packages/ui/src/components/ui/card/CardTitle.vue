<script setup lang="ts">
import type { HTMLAttributes } from 'vue'
import { cn } from '@mts241alikhlash/ui/utils'

const props = defineProps<{
  class?: HTMLAttributes['class']
  size?: 'md' | 'lg'
}>()
</script>

<template>
  <h3
    data-slot="card-title"
    :data-size="props.size"
    :class="
      cn(
        'text-base leading-none font-medium min-w-0',
        props.size === 'md' && 'text-control',
        props.size === 'lg' && 'text-base font-semibold',
        props.class,
      )
    "
  >
    <slot />
  </h3>
</template>
