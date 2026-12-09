<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { LAYOUT_TYPE_LABELS } from '../config/placeholders'
import type { LetterCategoryWithSequence, LetterLayoutType } from '../types'

withDefaults(
  defineProps<{
    categories: LetterCategoryWithSequence[]
    categoryFilter: string
    layoutFilter: 'ALL' | LetterLayoutType
    inline?: boolean
  }>(),
  {
    inline: false,
  },
)

const emit = defineEmits<{
  'update:categoryFilter': [value: string]
  'update:layoutFilter': [value: 'ALL' | LetterLayoutType]
}>()

const categoryFilterId = useId()
const layoutFilterId = useId()

function handleCategoryChange(value: AcceptableValue): void {
  if (typeof value === 'string') {
    emit('update:categoryFilter', value)
  }
}

function handleLayoutChange(value: AcceptableValue): void {
  if (value === 'ALL' || value === 'FORMAL_LETTER' || value === 'DECREE') {
    emit('update:layoutFilter', value)
  }
}
</script>

<template>
  <FloatingLabelField
    label="Kategori"
    :for="categoryFilterId"
    :class="inline ? 'w-fit min-w-40' : undefined"
    floating
  >
    <Select
      :model-value="categoryFilter"
      @update:model-value="handleCategoryChange"
    >
      <SelectTrigger
        :id="categoryFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Kategori</SelectItem>
        <SelectItem
          v-for="cat in categories"
          :key="cat.id"
          :value="cat.id"
        >
          {{ cat.code }} — {{ cat.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Tata Letak"
    :for="layoutFilterId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      :model-value="layoutFilter"
      @update:model-value="handleLayoutChange"
    >
      <SelectTrigger
        :id="layoutFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Tata Letak</SelectItem>
        <SelectItem
          v-for="(label, key) in LAYOUT_TYPE_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
