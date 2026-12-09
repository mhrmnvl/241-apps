<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  ENTITY_SOURCE_LABELS,
  LAYOUT_TYPE_LABELS,
} from '../config/placeholders'
import type { LetterCategoryWithSequence } from '../types'

defineProps<{
  categories: LetterCategoryWithSequence[]
  disabled?: boolean
}>()

const emit = defineEmits<{
  categoryChange: [value: AcceptableValue]
}>()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value }"
      name="categoryId"
      label="Kategori Surat"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="emit('categoryChange', $event)"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih kategori" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="cat in categories"
            :key="cat.id"
            :value="cat.id"
          >
            {{ cat.code }} — {{ cat.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Template"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="layoutType"
      label="Tata Letak Surat"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger
            class="w-full"
            data-testid="template-layout-select"
          >
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="(label, key) in LAYOUT_TYPE_LABELS"
            :key="key"
            :value="key"
          >
            {{ label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="entitySource"
      label="Sumber Data SIAKAD"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="(label, key) in ENTITY_SOURCE_LABELS"
            :key="key"
            :value="key"
          >
            {{ label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="defaultSubject"
      label="Perihal Default"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="defaultAttachmentLabel"
      label="Label Lampiran Default"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
