<script setup lang="ts">
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { LAYOUT_TYPE_LABELS } from '@/features/correspondence/templates/config/placeholders'
import type {
  LetterCategoryWithSequence,
  LetterLayoutType,
  LetterTemplate,
} from '@/features/correspondence/templates/types'

defineProps<{
  templateId: string
  categoryId: string
  layoutType: LetterLayoutType
  activeCategories: LetterCategoryWithSequence[]
  activeTemplates: LetterTemplate[]
  disabled: boolean
  categoryDisabled: boolean
}>()

const emit = defineEmits<{
  'template-change': [value: string]
  'category-change': [value: string]
  'layout-change': [value: LetterLayoutType]
}>()

const LAYOUT_OPTIONS = Object.entries(LAYOUT_TYPE_LABELS) as [
  LetterLayoutType,
  string,
][]

function onTemplateChange(value: AcceptableValue): void {
  if (typeof value === 'string') emit('template-change', value)
}

function onCategoryChange(value: AcceptableValue): void {
  if (typeof value === 'string') emit('category-change', value)
}

function onLayoutChange(value: AcceptableValue): void {
  if (value === 'FORMAL_LETTER' || value === 'DECREE') {
    emit('layout-change', value)
  }
}
</script>

<template>
  <FloatingLabelField
    label="Template Surat (Opsional)"
    floating
  >
    <Select
      :model-value="templateId"
      :disabled="disabled"
      data-testid="outgoing-template-select"
      @update:model-value="onTemplateChange"
    >
      <SelectTrigger class="w-full">
        <SelectValue placeholder="Pilih template" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="NONE">Tanpa Template</SelectItem>
        <SelectItem
          v-for="tpl in activeTemplates"
          :key="tpl.id"
          :value="tpl.id"
        >
          {{ tpl.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Kategori Surat"
    required
    floating
  >
    <Select
      :model-value="categoryId"
      :disabled="categoryDisabled"
      data-testid="outgoing-category-select"
      @update:model-value="onCategoryChange"
    >
      <SelectTrigger class="w-full">
        <SelectValue placeholder="Pilih kategori" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="cat in activeCategories"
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
    required
    floating
  >
    <Select
      :model-value="layoutType"
      :disabled="disabled"
      data-testid="outgoing-layout-select"
      @update:model-value="onLayoutChange"
    >
      <SelectTrigger class="w-full">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="[key, label] in LAYOUT_OPTIONS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
