<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import StudentPickerField from '@/features/counseling/references/components/StudentPickerField.vue'
import { LETTER_TYPE_LABELS } from '@/shared/labels'
import type {
  DispensationSubjectDraft,
  LetterSubjectKind,
  LetterType,
} from '../types'
import DispensationSubjectsEditor from './DispensationSubjectsEditor.vue'
import LetterRecipientFields from './LetterRecipientFields.vue'

defineProps<{
  isEditing: boolean
  letterType: LetterType
  subjectKind: LetterSubjectKind
  subjects: readonly DispensationSubjectDraft[]
  subjectsError?: string
  disabled?: boolean
}>()

const emit = defineEmits<{
  letterTypeChange: [type: LetterType]
  'update:subjectKind': [kind: LetterSubjectKind]
  'update:subjects': [subjects: DispensationSubjectDraft[]]
}>()

const letterTypes: readonly LetterType[] = [
  'PARENT_SUMMONS',
  'WARNING_LETTER',
  'STATEMENT_LETTER',
  'DISPENSATION',
  'ATTENDANCE_NOTICE',
]
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
      <FloatingField
        v-if="!isEditing"
        v-slot="{ value, handleChange }"
        name="letterType"
        label="Jenis Surat"
        always-float
        required
      >
        <Select
          :model-value="value"
          :disabled="disabled"
          @update:model-value="
            (val) => {
              const next = val as LetterType
              handleChange(next)
              emit('letterTypeChange', next)
            }
          "
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="item in letterTypes"
              :key="item"
              :value="item"
            >
              {{ LETTER_TYPE_LABELS[item] }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>
      <div
        v-else
        class="rounded-md border bg-muted/30 px-3 py-2 text-sm"
      >
        <p class="text-xs text-muted-foreground">Jenis Surat</p>
        <p class="font-medium">{{ LETTER_TYPE_LABELS[letterType] }}</p>
      </div>

      <FloatingField
        v-slot="{ value, handleChange }"
        name="letterDate"
        label="Tanggal Surat"
        always-float
        required
      >
        <FormControl>
          <DatePicker
            :model-value="typeof value === 'string' ? value : ''"
            :disabled="disabled"
            @update:model-value="handleChange"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="city"
        label="Kota Penetapan"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="80"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="attachmentLabel"
        label="Lampiran"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="100"
            placeholder="-"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <div
        :class="
          letterType === 'DISPENSATION'
            ? 'sm:col-span-2 lg:col-span-4'
            : 'lg:col-span-2'
        "
      >
        <FloatingField
          v-slot="{ componentField }"
          name="subject"
          label="Perihal Surat"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="300"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
      </div>

      <div
        v-if="letterType !== 'DISPENSATION'"
        class="lg:col-span-2"
      >
        <StudentPickerField
          required
          :disabled="disabled"
        />
      </div>
    </div>

    <DispensationSubjectsEditor
      v-if="letterType === 'DISPENSATION'"
      :subject-kind="subjectKind"
      :subjects="subjects"
      :error-message="subjectsError"
      :disabled="disabled"
      @update:subject-kind="emit('update:subjectKind', $event)"
      @update:subjects="emit('update:subjects', $event)"
    />

    <LetterRecipientFields :disabled="disabled" />
  </div>
</template>
