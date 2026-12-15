<script setup lang="ts">
import { AlertCircle, AlertTriangle } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import AssessmentItemScopeSelects from './AssessmentItemScopeSelects.vue'

defineProps<{
  isEditing: boolean
  isExamOnly: boolean
  showRenameWarning: boolean
  formError: string | null
  gradeOptions: FilterOption[]
  classroomOptions: FilterOption[]
  subjectOptions: FilterOption[]
  typeOptions: FilterOption[]
}>()

const emit = defineEmits<{
  gradeChange: [gradeId: string]
  classroomChange: [classroomId: string]
}>()
</script>

<template>
  <AssessmentItemScopeSelects
    v-if="!isEditing"
    :grade-options="gradeOptions"
    :classroom-options="classroomOptions"
    :subject-options="subjectOptions"
    @grade-change="(g) => emit('gradeChange', g)"
    @classroom-change="(c) => emit('classroomChange', c)"
  />

  <FloatingField
    v-slot="{ value, handleChange }"
    name="type"
    label="Tipe"
    required
  >
    <FormControl>
      <Select
        :model-value="String(value ?? '')"
        @update:model-value="(next) => handleChange(String(next ?? ''))"
      >
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih tipe" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="opt in typeOptions"
            :key="opt.value"
            :value="opt.value"
          >
            {{ opt.label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="name"
    :label="isExamOnly ? 'Nama Ujian' : 'Nama Tugas'"
    required
  >
    <FormControl>
      <Input
        :model-value="String(value ?? '')"
        @update:model-value="(v) => handleChange(String(v))"
      />
    </FormControl>
  </FloatingField>

  <Alert
    v-if="showRenameWarning"
    class="border-warning/30 bg-warning/10 text-warning"
  >
    <AlertTriangle class="size-4" />
    <AlertDescription class="text-warning">
      Nama ini dipakai sebagai nama TP/LM di RDM. Kalau sudah dikirim ke RDM,
      mengganti nama akan membuat TP/LM baru di sana. Nama untuk RDM maksimal 50
      karakter.
    </AlertDescription>
  </Alert>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="material"
    label="Ringkasan TP/Lingkup Materi"
  >
    <FormControl>
      <Textarea
        rows="3"
        maxlength="500"
        :model-value="String(value ?? '')"
        @update:model-value="(v) => handleChange(String(v))"
      />
    </FormControl>
  </FloatingField>

  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="assessmentDate"
      label="Tanggal"
    >
      <FormControl>
        <DatePicker
          :model-value="String(value ?? '')"
          allow-future-dates
          placeholder="Pilih tanggal"
          @update:model-value="(v) => handleChange(String(v ?? ''))"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="maxScore"
      label="Skor Maksimal"
    >
      <FormControl>
        <Input
          type="number"
          min="1"
          max="100"
          :model-value="Number(value ?? 100)"
          @update:model-value="(v) => handleChange(Number(v))"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="kktp"
      label="Nilai Batas Ketercapaian (KKTP)"
    >
      <FormControl>
        <Input
          type="number"
          min="0"
          max="100"
          step="1"
          :model-value="
            value === null || value === undefined ? '' : String(value)
          "
          @update:model-value="
            (v) =>
              handleChange(
                v === '' || v === null || v === undefined ? null : Number(v),
              )
          "
        />
      </FormControl>
    </FloatingField>
  </div>

  <Alert
    v-if="formError"
    variant="destructive"
  >
    <AlertCircle class="size-4" />
    <AlertTitle>Kesalahan Sistem</AlertTitle>
    <AlertDescription>{{ formError }}</AlertDescription>
  </Alert>
</template>
