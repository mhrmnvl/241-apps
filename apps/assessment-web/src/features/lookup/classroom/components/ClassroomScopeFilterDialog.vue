<script setup lang="ts">
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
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
import type { Semester } from '@/features/lookup/semester'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
} from '@/features/lookup/teaching-assignment'
import type { ScopedClassroom } from '../composables/useScopedClassrooms'
import ClassroomScopeFilters from './ClassroomScopeFilters.vue'

defineProps<{
  semesters: Semester[]
  gradeOptions: FilterOption[]
  classrooms: ScopedClassroom[]
  withoutAll?: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })

function reset() {
  gradeId.value = EVERY_GRADE
  classroomId.value = EVERY_CLASSROOM
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter</DialogTitle>
        <DialogDescription>
          Pilih tahun ajaran, semester, tingkat, dan kelas.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <ClassroomScopeFilters
          v-model:semester-id="semesterId"
          v-model:grade-id="gradeId"
          v-model:classroom-id="classroomId"
          :semesters="semesters"
          :grade-options="gradeOptions"
          :classrooms="classrooms"
          :without-all="withoutAll"
          full-width
        />
        <slot />
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          variant="outline"
          :disabled="gradeId === EVERY_GRADE && classroomId === EVERY_CLASSROOM"
          @click="reset"
        >
          Atur Ulang
        </Button>
        <Button @click="open = false">Tutup</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
