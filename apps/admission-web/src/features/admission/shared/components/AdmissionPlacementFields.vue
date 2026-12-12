<script setup lang="ts">
import { FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { ADMISSION_TYPE_LABELS } from '../constants'
import type { AdmissionGradeDto } from '../types'
import AdmissionField from './AdmissionField.vue'

defineProps<{ grades: AdmissionGradeDto[]; disabled?: boolean }>()
</script>

<template>
  <AdmissionField
    v-slot="{ value, handleChange }"
    name="admissionType"
    label="Jenis Pendaftaran"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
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
          v-for="(label, type) in ADMISSION_TYPE_LABELS"
          :key="type"
          :value="type"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange }"
    name="targetGradeId"
    label="Tingkat Kelas yang Dituju"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="disabled || grades.length === 0"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="grade in grades"
          :key="grade.id"
          :value="grade.id"
        >
          {{ gradeText(grade.name ?? String(grade.level)) }}
        </SelectItem>
      </SelectContent>
    </Select>
  </AdmissionField>
</template>
