<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{
  index: number
  isDoubtful: boolean
  isLast: boolean
  submitting: boolean
  controlsLocked: boolean
  canSubmit: boolean
  nextLabel: string
}>()

const emit = defineEmits<{
  prev: []
  toggleDoubtful: []
  next: []
}>()
</script>

<template>
  <div
    class="z-20 shrink-0 border-t border-border bg-card px-2 pt-2.5 pb-[calc(0.625rem+env(safe-area-inset-bottom))]"
  >
    <div class="grid grid-cols-3 gap-2">
      <Button
        variant="outline"
        class="h-11 px-2 text-[13px] font-medium"
        :disabled="index === 0 || submitting"
        @click="emit('prev')"
      >
        Sebelumnya
      </Button>
      <button
        type="button"
        class="h-11 rounded-lg border px-2 text-[13px] font-medium disabled:cursor-not-allowed disabled:opacity-60"
        :class="
          isDoubtful
            ? 'border-warning bg-warning-soft text-warning'
            : 'border-border bg-transparent text-foreground/80'
        "
        :disabled="controlsLocked"
        @click="emit('toggleDoubtful')"
      >
        Ragu-ragu
      </button>
      <Button
        class="h-11 px-2 text-[13px] font-medium leading-tight"
        :class="
          isLast
            ? 'bg-success text-white hover:bg-success'
            : 'bg-primary text-primary-foreground'
        "
        :disabled="controlsLocked || (isLast && !canSubmit)"
        @click="emit('next')"
      >
        {{ nextLabel }}
      </Button>
    </div>
  </div>
</template>
