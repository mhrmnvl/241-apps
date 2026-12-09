<script setup lang="ts">
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { BookCategory } from '../types'

defineProps<{
  categoryId: string
  availableOnly: boolean
  categories: readonly BookCategory[]
  fullWidth?: boolean
  checkboxId: string
}>()

const emit = defineEmits<{
  'update:categoryId': [value: string]
  'update:availableOnly': [value: boolean]
}>()

function onCategoryChange(value: AcceptableValue) {
  emit('update:categoryId', typeof value === 'string' ? value : 'ALL')
}
</script>

<template>
  <Select
    :model-value="categoryId"
    @update:model-value="onCategoryChange"
  >
    <SelectTrigger
      aria-label="Filter kategori"
      :class="fullWidth ? 'w-full' : 'w-44'"
    >
      <SelectValue placeholder="Semua kategori" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua kategori</SelectItem>
      <SelectItem
        v-for="cat in categories"
        :key="cat.id"
        :value="cat.id"
      >
        {{ cat.code }} · {{ cat.name }}
      </SelectItem>
    </SelectContent>
  </Select>

  <div class="flex h-[var(--control-h-md)] items-center gap-2 px-2">
    <Checkbox
      :id="checkboxId"
      :model-value="availableOnly"
      @update:model-value="emit('update:availableOnly', Boolean($event))"
    />
    <Label :for="checkboxId">Tersedia saja</Label>
  </div>
</template>
