<script setup lang="ts">
import { useId } from 'vue'
import { AppCombobox } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import { AcademicPeriodFilter, type Semester } from '@/features/lookup/semester'

defineProps<{
  semesters: Semester[]
  gradeOptions: FilterOption[]
  classroomOptions: FilterOption[]
  subjectOptions: FilterOption[]
  hasGradeChoice: boolean
  hasClassroomChoice: boolean
  hasSubjectChoice: boolean
  gradeSelected: boolean
  classroomSelected: boolean
  fullWidth?: boolean
}>()

const semesterModel = defineModel<string>('semesterId', { required: true })
const gradeModel = defineModel<string>('gradeId', { required: true })
const classroomModel = defineModel<string>('classroomId', { required: true })
const subjectModel = defineModel<string>('subjectId', { required: true })

const id = useId()
</script>

<template>
  <AcademicPeriodFilter
    v-model:semester-id="semesterModel"
    :semesters="semesters"
    :full-width="fullWidth"
  />

  <FloatingLabelField
    v-if="hasGradeChoice"
    label="Tingkat"
    :for="`${id}-grade`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    floating
  >
    <Select v-model="gradeModel">
      <SelectTrigger
        :id="`${id}-grade`"
        class="w-full"
      >
        <SelectValue placeholder="Pilih tingkat" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="g in gradeOptions"
          :key="g.value"
          :value="g.value"
        >
          {{ g.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    v-if="hasClassroomChoice"
    label="Kelas"
    :for="`${id}-classroom`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    floating
  >
    <Select
      v-model="classroomModel"
      :disabled="!gradeSelected"
    >
      <SelectTrigger
        :id="`${id}-classroom`"
        class="w-full"
      >
        <SelectValue placeholder="Pilih kelas" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="c in classroomOptions"
          :key="c.value"
          :value="c.value"
        >
          {{ c.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    v-if="hasSubjectChoice"
    label="Mata Pelajaran"
    :for="`${id}-subject`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-44 max-w-64 shrink-0'"
    floating
  >
    <AppCombobox
      v-model="subjectModel"
      :clearable="false"
      :disabled="!classroomSelected"
      :options="subjectOptions"
      placeholder="Pilih mapel"
      search-placeholder="Cari mata pelajaran..."
      empty-text="Mata pelajaran tidak ditemukan."
    />
  </FloatingLabelField>
</template>
