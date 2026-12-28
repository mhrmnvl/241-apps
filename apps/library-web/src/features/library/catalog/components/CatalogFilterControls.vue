<script setup lang="ts">
import { SelectFilter } from '@mts241alikhlash/ui'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Label } from '@mts241alikhlash/ui/label'
import type { BookCategory } from '../types'

defineProps<{
  categories: readonly BookCategory[]
  checkboxId: string
  fullWidth?: boolean
}>()

const categoryId = defineModel<string>('categoryId', { required: true })
const availableOnly = defineModel<boolean>('availableOnly', { required: true })
</script>

<template>
  <SelectFilter
    v-model="categoryId"
    label="Kategori"
    :options="[
      { value: 'ALL', label: 'Semua kategori' },
      ...categories.map((category) => ({
        value: category.id,
        label: `${category.code} · ${category.name}`,
      })),
    ]"
    :class="fullWidth && 'w-full'"
  />

  <div
    class="flex h-[var(--control-h-md)] items-center gap-2 rounded-r-md border border-input px-2 max-md:rounded-l-md"
  >
    <Checkbox
      :id="checkboxId"
      v-model="availableOnly"
    />
    <Label :for="checkboxId">Tersedia saja</Label>
  </div>
</template>
