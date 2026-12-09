<script setup lang="ts">
import { ArrowDown, ArrowUp, Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { DecreeDecision } from '../types'

withDefaults(
  defineProps<{
    decisions: DecreeDecision[]
    disabled?: boolean
  }>(),
  {
    disabled: false,
  },
)

const emit = defineEmits<{
  add: []
  update: [index: number, field: 'ordinal' | 'content', value: string | number]
  remove: [index: number]
  move: [index: number, direction: -1 | 1]
  focusContent: [index: number]
}>()
</script>

<template>
  <div class="space-y-2 rounded-md border bg-muted/20 p-3">
    <div class="flex items-center justify-between gap-2">
      <p class="text-control font-semibold text-foreground">
        Memutuskan / Diktum
      </p>
      <Button
        v-if="!disabled"
        type="button"
        variant="outline"
        size="xs"
        data-testid="decree-add-decision"
        @click="emit('add')"
      >
        <Plus aria-hidden="true" />
        Tambah Diktum
      </Button>
    </div>

    <div
      v-for="(decision, index) in decisions"
      :key="`decision-${index}`"
      class="flex flex-col gap-2 rounded-md border bg-background p-2 sm:flex-row sm:items-start"
    >
      <FloatingLabelField
        label="Diktum"
        required
        :floating="Boolean(decision.ordinal)"
        class="sm:w-36"
      >
        <Input
          :model-value="decision.ordinal"
          :disabled="disabled"
          @update:model-value="emit('update', index, 'ordinal', $event)"
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Isi Keputusan"
        required
        floating
        class="flex-1"
      >
        <Textarea
          :model-value="decision.content"
          rows="2"
          :disabled="disabled"
          @focus="emit('focusContent', index)"
          @update:model-value="emit('update', index, 'content', $event)"
        />
      </FloatingLabelField>

      <div
        v-if="!disabled"
        class="flex shrink-0 items-center gap-1 pt-3"
      >
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          :aria-label="`Naikkan diktum ${index + 1}`"
          :disabled="index === 0"
          :data-testid="`decree-decisions-move-up-${index}`"
          @click="emit('move', index, -1)"
        >
          <ArrowUp />
        </Button>
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          :aria-label="`Turunkan diktum ${index + 1}`"
          :disabled="index === decisions.length - 1"
          :data-testid="`decree-decisions-move-down-${index}`"
          @click="emit('move', index, 1)"
        >
          <ArrowDown />
        </Button>
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          :aria-label="`Hapus diktum ${index + 1}`"
          :disabled="decisions.length <= 1"
          :data-testid="`decree-decisions-remove-${index}`"
          @click="emit('remove', index)"
        >
          <Trash2 class="text-destructive" />
        </Button>
      </div>
    </div>
  </div>
</template>
