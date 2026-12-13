<script setup lang="ts">
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import type { SeatGenerateRules } from '../types'

defineProps<{
  order: SeatGenerateRules['order']
  lanesPerSide: number
  separateGender: boolean
  spreadGrades: boolean
  spreadClassrooms: boolean
}>()

const emit = defineEmits<{
  'update:order': [value: SeatGenerateRules['order']]
  'update:lanesPerSide': [value: number]
  'update:separateGender': [value: boolean]
  'update:spreadGrades': [value: boolean]
  'update:spreadClassrooms': [value: boolean]
}>()

function onOrderChange(value: AcceptableValue) {
  emit('update:order', value === 'random' ? 'random' : 'alphabetical')
}
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingLabelField
      label="Urutan"
      :for="'seat-generate-order'"
      floating
    >
      <Select
        :model-value="order"
        @update:model-value="onOrderChange"
      >
        <SelectTrigger
          id="seat-generate-order"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="alphabetical">Abjad</SelectItem>
          <SelectItem value="random">Acak</SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>
    <FloatingLabelField
      label="Lajur per sisi"
      :for="'seat-generate-lanes'"
      floating
    >
      <Input
        id="seat-generate-lanes"
        :model-value="lanesPerSide"
        type="number"
        min="1"
        @update:model-value="emit('update:lanesPerSide', Number($event))"
      />
    </FloatingLabelField>
  </div>
  <div class="space-y-2">
    <label class="flex items-center gap-2 text-control">
      <Checkbox
        :model-value="separateGender"
        @update:model-value="emit('update:separateGender', Boolean($event))"
      />
      Pisahkan laki-laki dan perempuan
    </label>
    <label class="flex items-center gap-2 text-control">
      <Checkbox
        :model-value="spreadGrades"
        @update:model-value="emit('update:spreadGrades', Boolean($event))"
      />
      Selang-seling tingkat
    </label>
    <label class="flex items-center gap-2 text-control">
      <Checkbox
        :model-value="spreadClassrooms"
        @update:model-value="emit('update:spreadClassrooms', Boolean($event))"
      />
      Selang-seling rombel
    </label>
  </div>
</template>
