<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{
  activeCount: number
}>()

const emit = defineEmits<{
  click: []
}>()
</script>

<template>
  <Button
    type="button"
    variant="outline"
    class="relative shrink-0"
    @click="emit('click')"
  >
    <Filter class="size-4" />
    Filter
    <span
      v-if="activeCount > 0"
      class="bg-primary text-primary-foreground flex size-4 items-center justify-center rounded-full text-[10px] font-semibold"
    >
      {{ activeCount }}
    </span>
  </Button>
</template>
