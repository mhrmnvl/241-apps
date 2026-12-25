<script setup lang="ts">
import { AppCombobox, FormDialog } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  examTypeLabel,
  type ExamCategory,
  type ExamType,
} from '@/features/exam-shared/examType'
import { useScheduleForm } from '../composables/useScheduleForm'
import type { ExamSchedule } from '../types'
import ScheduleTargetFields from './ScheduleTargetFields.vue'
import ScheduleWindowFields from './ScheduleWindowFields.vue'

const props = defineProps<{
  open: boolean
  schedule?: ExamSchedule | null
  category?: ExamCategory
  eventId?: string
  date?: string
  packageId?: string
  packageGradeId?: string
  packageTitle?: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  saved: [type: ExamType]
}>()

const {
  isEdit,
  allowedTypes,
  typeLocked,
  isSubmitting,
  values,
  classrooms,
  classroomsLoaded,
  saveError,
  isExamType,
  periodOptions,
  packageOptions,
  packageName,
  onSubmit,
  close,
} = useScheduleForm(props, emit)
</script>

<template>
  <FormDialog
    :open="open"
    :title="isEdit ? 'Ubah Jadwal' : 'Tambah Jadwal'"
    description="Atur periode, paket, kelas, waktu, dan durasi ujian."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="isSubmitting"
    size="xl"
    two-columns
    :error-message="saveError"
    @update:open="close"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <FloatingField
      v-if="isExamType"
      v-slot="{ value, handleChange }"
      name="eventId"
      label="Periode ujian"
      required
    >
      <div class="content-start">
        <FormControl>
          <AppCombobox
            :model-value="typeof value === 'string' ? value : ''"
            :options="periodOptions"
            :disabled="!isEdit && Boolean(props.eventId)"
            placeholder="Pilih periode ujian"
            @update:model-value="handleChange"
          />
        </FormControl>
      </div>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="type"
      label="Jenis"
      required
      :class="isExamType ? '' : 'sm:col-span-2'"
    >
      <div class="content-start">
        <Select
          :model-value="
            typeof value === 'string' && value !== '' ? value : undefined
          "
          :disabled="typeLocked || (!isEdit && Boolean(props.eventId))"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih jenis" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in allowedTypes"
              :key="option"
              :value="option"
            >
              {{ examTypeLabel(option) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>

    <ScheduleTargetFields
      v-if="!isEdit"
      :fixed-package-id="props.packageId"
      :package-name="packageName"
      :package-options="packageOptions"
      :selected-package-id="values.packageId ?? ''"
      :classrooms="classrooms"
      :classrooms-loaded="classroomsLoaded"
    />

    <ScheduleWindowFields :lock-start-date="!isEdit && Boolean(props.date)" />
  </FormDialog>
</template>
