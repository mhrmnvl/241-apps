<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type {
  LetterCategoryWithSequence,
  LetterLayoutType,
  LetterTemplate,
} from '@/features/correspondence/templates/types'
import type {
  MetadataTextField,
  MetadataToggleField,
  OutgoingEditorForm,
} from '../types'
import OutgoingSelectFields from './OutgoingSelectFields.vue'
import OutgoingToggleGrid from './OutgoingToggleGrid.vue'

defineProps<{
  form: OutgoingEditorForm
  activeCategories: LetterCategoryWithSequence[]
  activeTemplates: LetterTemplate[]
  disabled: boolean
  categoryDisabled: boolean
}>()

const emit = defineEmits<{
  'template-change': [value: string]
  'category-change': [value: string]
  'layout-change': [value: LetterLayoutType]
  'letter-date-change': [value: string]
  'hijri-date-input': [value: string | number]
  'update-text': [field: MetadataTextField, value: string]
  'update-toggle': [field: MetadataToggleField, value: boolean]
}>()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <OutgoingSelectFields
      :template-id="form.templateId"
      :category-id="form.categoryId"
      :layout-type="form.layoutType"
      :active-categories="activeCategories"
      :active-templates="activeTemplates"
      :disabled="disabled"
      :category-disabled="categoryDisabled"
      @template-change="emit('template-change', $event)"
      @category-change="emit('category-change', $event)"
      @layout-change="emit('layout-change', $event)"
    />

    <FloatingLabelField
      label="Kota"
      required
      :floating="Boolean(form.city)"
    >
      <Input
        :model-value="form.city"
        :disabled="disabled"
        @update:model-value="emit('update-text', 'city', String($event))"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Tanggal Surat (Masehi)"
      required
      floating
    >
      <DatePicker
        :model-value="form.letterDate"
        allow-future-dates
        :disabled="disabled"
        @update:model-value="emit('letter-date-change', $event)"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Tanggal Hijriah"
      :floating="Boolean(form.hijriDateText)"
    >
      <Input
        :model-value="form.hijriDateText"
        :disabled="disabled"
        @update:model-value="emit('hijri-date-input', $event)"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Perihal"
      required
      :floating="Boolean(form.subject)"
      class="sm:col-span-2"
    >
      <Input
        :model-value="form.subject"
        :disabled="disabled"
        data-testid="outgoing-subject-input"
        @update:model-value="emit('update-text', 'subject', String($event))"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Ringkasan Tujuan"
      :floating="Boolean(form.recipientSummary)"
    >
      <Input
        :model-value="form.recipientSummary"
        :disabled="disabled"
        @update:model-value="
          emit('update-text', 'recipientSummary', String($event))
        "
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Lampiran"
      :floating="Boolean(form.attachmentLabel)"
    >
      <Input
        :model-value="form.attachmentLabel"
        :disabled="disabled"
        @update:model-value="
          emit('update-text', 'attachmentLabel', String($event))
        "
      />
    </FloatingLabelField>
  </div>

  <OutgoingToggleGrid
    :layout-type="form.layoutType"
    :show-recipient-block="form.showRecipientBlock"
    :show-basmalah="form.showBasmalah"
    :show-hijri-date="form.showHijriDate"
    :show-closing-motto="form.showClosingMotto"
    :has-appendix="form.hasAppendix"
    :disabled="disabled"
    @toggle="(field, val) => emit('update-toggle', field, val)"
  />
</template>
