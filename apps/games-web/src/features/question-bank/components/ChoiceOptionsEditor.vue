<script setup lang="ts">
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { CHOICE_KEYS } from '../domain/types'
import type { ChoiceKey } from '../domain/types'

const props = defineProps<{
  optionA: string
  optionB: string
  optionC: string
  optionD: string
  correctKey: ChoiceKey
}>()

const emit = defineEmits<{
  'update:optionA': [value: string]
  'update:optionB': [value: string]
  'update:optionC': [value: string]
  'update:optionD': [value: string]
  'update:correctKey': [value: ChoiceKey]
}>()

function optionValue(key: ChoiceKey): string {
  if (key === 'A') return props.optionA
  if (key === 'B') return props.optionB
  if (key === 'C') return props.optionC
  return props.optionD
}

function updateOption(key: ChoiceKey, value: string): void {
  if (key === 'A') emit('update:optionA', value)
  else if (key === 'B') emit('update:optionB', value)
  else if (key === 'C') emit('update:optionC', value)
  else emit('update:optionD', value)
}
</script>

<template>
  <div class="space-y-3">
    <div class="grid gap-3 sm:grid-cols-2">
      <div
        v-for="key in CHOICE_KEYS"
        :key="key"
        class="space-y-1.5"
      >
        <Label :for="`opt-${key}`">
          Opsi {{ key }}
          <span
            v-if="key === 'A' || key === 'B'"
            class="text-destructive"
          >
            *
          </span>
        </Label>
        <Input
          :id="`opt-${key}`"
          :model-value="optionValue(key)"
          :placeholder="`Teks pilihan ${key}`"
          @update:model-value="updateOption(key, String($event))"
        />
      </div>
    </div>

    <div class="space-y-1.5">
      <Label>Kunci Jawaban Benar</Label>
      <div class="flex flex-wrap gap-2">
        <button
          v-for="key in CHOICE_KEYS"
          :key="key"
          type="button"
          class="rounded-md border px-4 py-1.5 text-sm font-semibold transition-colors"
          :class="
            correctKey === key
              ? 'border-primary bg-primary text-primary-foreground'
              : 'border-border bg-background text-foreground hover:bg-muted'
          "
          @click="emit('update:correctKey', key)"
        >
          Opsi {{ key }}
        </button>
      </div>
    </div>
  </div>
</template>
