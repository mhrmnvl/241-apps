<script setup lang="ts">
import { ArrowDown, ArrowUp, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'

const { canMove = true } = defineProps<{
  label: string
  isFirst: boolean
  isLast: boolean
  disabled: boolean
  canMove?: boolean
}>()

const emit = defineEmits<{ move: [step: -1 | 1]; remove: [] }>()
</script>

<template>
  <div class="flex shrink-0 items-center gap-1">
    <Button
      v-if="canMove"
      type="button"
      variant="outline"
      size="icon"
      :aria-label="`Naikkan ${label}`"
      :disabled="disabled || isFirst"
      @click="emit('move', -1)"
    >
      <ArrowUp
        class="size-4"
        aria-hidden="true"
      />
    </Button>
    <Button
      v-if="canMove"
      type="button"
      variant="outline"
      size="icon"
      :aria-label="`Turunkan ${label}`"
      :disabled="disabled || isLast"
      @click="emit('move', 1)"
    >
      <ArrowDown
        class="size-4"
        aria-hidden="true"
      />
    </Button>
    <Button
      type="button"
      variant="outline"
      size="icon"
      :aria-label="`Hapus ${label}`"
      :disabled="disabled"
      @click="emit('remove')"
    >
      <Trash2
        class="size-4"
        aria-hidden="true"
      />
    </Button>
  </div>
</template>
