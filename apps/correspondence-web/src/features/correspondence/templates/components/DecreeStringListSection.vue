<script setup lang="ts">
import { ArrowDown, ArrowUp, Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { DecreeStringListKey } from '../composables/useDecreeSectionsModel'

withDefaults(
  defineProps<{
    sectionKey: DecreeStringListKey
    title: string
    addLabel: string
    itemLabel: string
    emptyText: string
    items: string[]
    multiline?: boolean
    disabled?: boolean
  }>(),
  {
    multiline: true,
    disabled: false,
  },
)

const emit = defineEmits<{
  add: []
  update: [index: number, value: string | number]
  remove: [index: number]
  move: [index: number, direction: -1 | 1]
  focusItem: [index: number]
}>()
</script>

<template>
  <div class="space-y-2 rounded-md border bg-muted/20 p-3">
    <div class="flex items-center justify-between gap-2">
      <p class="text-control font-semibold text-foreground">
        {{ title }}
      </p>
      <Button
        v-if="!disabled"
        type="button"
        variant="outline"
        size="xs"
        :data-testid="`decree-add-${sectionKey}`"
        @click="emit('add')"
      >
        <Plus aria-hidden="true" />
        {{ addLabel }}
      </Button>
    </div>

    <p
      v-if="items.length === 0"
      class="text-control text-muted-foreground"
    >
      {{ emptyText }}
    </p>

    <div
      v-for="(item, index) in items"
      :key="`${sectionKey}-${index}`"
      class="flex items-start gap-2"
    >
      <FloatingLabelField
        :label="`${itemLabel} ${index + 1}`"
        :floating="multiline || Boolean(item)"
        class="flex-1"
      >
        <Textarea
          v-if="multiline"
          :model-value="item"
          rows="2"
          :disabled="disabled"
          @focus="emit('focusItem', index)"
          @update:model-value="emit('update', index, $event)"
        />
        <Input
          v-else
          :model-value="item"
          :disabled="disabled"
          @focus="emit('focusItem', index)"
          @update:model-value="emit('update', index, $event)"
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
          :aria-label="`Naikkan ${title} ${index + 1}`"
          :disabled="index === 0"
          :data-testid="`decree-${sectionKey}-move-up-${index}`"
          @click="emit('move', index, -1)"
        >
          <ArrowUp />
        </Button>
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          :aria-label="`Turunkan ${title} ${index + 1}`"
          :disabled="index === items.length - 1"
          :data-testid="`decree-${sectionKey}-move-down-${index}`"
          @click="emit('move', index, 1)"
        >
          <ArrowDown />
        </Button>
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          :aria-label="`Hapus ${title} ${index + 1}`"
          :data-testid="`decree-${sectionKey}-remove-${index}`"
          @click="emit('remove', index)"
        >
          <Trash2 class="text-destructive" />
        </Button>
      </div>
    </div>
  </div>
</template>
