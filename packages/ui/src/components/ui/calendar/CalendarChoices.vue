<script setup lang="ts">
import { buttonVariants } from '@mts241alikhlash/ui/button'
import { cn } from '@mts241alikhlash/ui/utils'

defineProps<{
  choices: { value: number; label: string; disabled: boolean }[]
  selected: number
}>()

const emit = defineEmits<{ select: [value: number] }>()
</script>

<template>
  <div class="grid grid-cols-3 gap-2 mt-3">
    <button
      v-for="choice in choices"
      :key="choice.value"
      type="button"
      :disabled="choice.disabled"
      :class="
        cn(
          buttonVariants({
            variant: choice.value === selected ? 'default' : 'ghost',
          }),
          'h-[var(--control-h-md,2rem)] text-control tabular-nums w-full shadow-none',
          choice.disabled &&
            'opacity-30 pointer-events-none cursor-not-allowed',
        )
      "
      @click="emit('select', choice.value)"
    >
      {{ choice.label }}
    </button>
  </div>
</template>
