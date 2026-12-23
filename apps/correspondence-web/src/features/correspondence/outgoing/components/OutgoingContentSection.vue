<script setup lang="ts">
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import DecreeSectionsEditor from '@/features/correspondence/templates/components/DecreeSectionsEditor.vue'
import RichTextEditor from '@/features/correspondence/templates/components/RichTextEditor.vue'
import type { PlaceholderItem } from '@/features/correspondence/templates/config/placeholders'
import type {
  DecreeSections,
  LetterLayoutType,
  TemplateEntitySource,
} from '@/features/correspondence/templates/types'
import type {
  DirectoryEmployeePayload,
  DirectoryEmployeesTablePayload,
  DirectoryStudentPayload,
} from '../types'
import DirectoryEntityPicker from './DirectoryEntityPicker.vue'

defineProps<{
  layoutType: LetterLayoutType
  showRecipientBlock: boolean
  hasAppendix: boolean
  pickerKey: string
  isEditable: boolean
  isSaving: boolean
  activeEntitySource: TemplateEntitySource
  activePlaceholders: readonly PlaceholderItem[]
}>()

const emit = defineEmits<{
  'apply-student': [payload: DirectoryStudentPayload]
  'apply-employee': [payload: DirectoryEmployeePayload]
  'apply-employees-table': [payload: DirectoryEmployeesTablePayload]
  'picker-degraded': [value: boolean]
}>()

const recipientHtml = defineModel<string>('recipientHtml', { required: true })
const bodyHtml = defineModel<string>('bodyHtml', { required: true })
const decreeSections = defineModel<DecreeSections>('decreeSections', {
  required: true,
})
const appendixTitle = defineModel<string>('appendixTitle', { required: true })
const appendixHtml = defineModel<string>('appendixHtml', { required: true })
</script>

<template>
  <DirectoryEntityPicker
    v-if="isEditable"
    :key="pickerKey"
    :entity-source="activeEntitySource"
    :disabled="isSaving"
    @apply-student="emit('apply-student', $event)"
    @apply-employee="emit('apply-employee', $event)"
    @apply-employees-table="emit('apply-employees-table', $event)"
    @degraded="emit('picker-degraded', $event)"
  />

  <div
    v-if="layoutType === 'FORMAL_LETTER' && showRecipientBlock"
    class="space-y-2"
  >
    <Label>Blok Tujuan (Kepada Yth.)</Label>
    <RichTextEditor
      v-model="recipientHtml"
      label="Blok Tujuan"
      min-height-class="min-h-20"
      :placeholders="activePlaceholders"
      :disabled="!isEditable || isSaving"
    />
  </div>

  <div
    v-if="layoutType === 'FORMAL_LETTER'"
    class="space-y-2"
  >
    <Label>Isi Surat</Label>
    <RichTextEditor
      v-model="bodyHtml"
      label="Isi Surat"
      :placeholders="activePlaceholders"
      :disabled="!isEditable || isSaving"
    />
  </div>

  <div
    v-else
    class="space-y-2"
  >
    <Label>Struktur Surat Keputusan (SK)</Label>
    <DecreeSectionsEditor
      v-model="decreeSections"
      :placeholders="activePlaceholders"
      :disabled="!isEditable || isSaving"
    />
  </div>

  <div
    v-if="hasAppendix"
    class="space-y-3 rounded-md border p-3"
  >
    <FloatingLabelField
      label="Judul Halaman Lampiran"
      :floating="Boolean(appendixTitle)"
    >
      <Input
        :model-value="appendixTitle"
        :disabled="!isEditable || isSaving"
        @update:model-value="appendixTitle = String($event)"
      />
    </FloatingLabelField>

    <div class="space-y-2">
      <Label>Isi Lampiran</Label>
      <RichTextEditor
        v-model="appendixHtml"
        label="Isi Lampiran"
        :placeholders="activePlaceholders"
        :disabled="!isEditable || isSaving"
      />
    </div>
  </div>
</template>
