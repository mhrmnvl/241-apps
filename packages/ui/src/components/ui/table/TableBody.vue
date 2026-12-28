<script setup lang="ts">
import type { HTMLAttributes } from 'vue'
import { cn } from '@mts241alikhlash/ui/utils'

const props = defineProps<{
  class?: HTMLAttributes['class']
}>()
</script>

<template>
  <tbody
    data-slot="table-body"
    :class="
      cn(
        '[&_tr:last-child]:border-0 [:where(&>tr:nth-child(even))]:bg-table-stripe',
        props.class,
      )
    "
  >
    <slot />
  </tbody>
</template>
