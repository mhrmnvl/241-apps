<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import type { Semester } from '@/features/lookup/semester'
import AssessmentItemFilters from './AssessmentItemFilters.vue'

defineProps<{
  title: string
  semesters: Semester[]
  gradeOptions: FilterOption[]
  classroomOptions: FilterOption[]
  subjectOptions: FilterOption[]
  hasGradeChoice: boolean
  hasClassroomChoice: boolean
  hasSubjectChoice: boolean
  gradeSelected: boolean
  classroomSelected: boolean
  activeFiltersCount: number
}>()

const emit = defineEmits<{ reset: [] }>()
const open = defineModel<boolean>('open', { required: true })
const semesterModel = defineModel<string>('semesterId', { required: true })
const gradeModel = defineModel<string>('gradeId', { required: true })
const classroomModel = defineModel<string>('classroomId', { required: true })
const subjectModel = defineModel<string>('subjectId', { required: true })
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter {{ title }}</DialogTitle>
        <DialogDescription>
          Pilih periode, tingkat, kelas, dan mata pelajaran untuk menampilkan
          data.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <AssessmentItemFilters
          v-model:semester-id="semesterModel"
          v-model:grade-id="gradeModel"
          v-model:classroom-id="classroomModel"
          v-model:subject-id="subjectModel"
          :semesters="semesters"
          :grade-options="gradeOptions"
          :classroom-options="classroomOptions"
          :subject-options="subjectOptions"
          :has-grade-choice="hasGradeChoice"
          :has-classroom-choice="hasClassroomChoice"
          :has-subject-choice="hasSubjectChoice"
          :grade-selected="gradeSelected"
          :classroom-selected="classroomSelected"
          full-width
        />
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          variant="outline"
          :disabled="activeFiltersCount === 0"
          @click="emit('reset')"
        >
          Atur Ulang
        </Button>
        <Button @click="open = false">Tutup</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
