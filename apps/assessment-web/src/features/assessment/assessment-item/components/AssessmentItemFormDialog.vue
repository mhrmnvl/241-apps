<script setup lang="ts">
import { computed, toRefs } from 'vue'
import { Loader2 } from '@lucide/vue'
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
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { gradeIdOf } from '@/features/lookup/classroom'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import { useAssessmentItemForm } from '../composables/useAssessmentItemForm'
import {
  ASSESSMENT_TYPES,
  ASSESSMENT_TYPE_LABELS,
  type ClassroomOption,
} from '../constants/category'
import type { AssessmentItem } from '../types'
import AssessmentItemFormFields from './AssessmentItemFormFields.vue'

const props = defineProps<{
  open: boolean
  assignments: TeachingAssignment[]
  classrooms: ClassroomOption[]
  subjects: { id: string; name: string }[]
  initialClassroomId: string | null
  initialSubjectId: string | null
  editData?: AssessmentItem | null
  allowedTypes?: AssessmentItem['type'][]
  defaultType?: AssessmentItem['type']
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'save-success': []
}>()

const open = computed({
  get: () => props.open,
  set: (value: boolean) => emit('update:open', value),
})

const { editData } = toRefs(props)

const allTypeOptions = ASSESSMENT_TYPES.map((value) => ({
  value,
  label: ASSESSMENT_TYPE_LABELS[value],
}))

const typeOptions = computed(() =>
  props.allowedTypes?.length
    ? allTypeOptions.filter((opt) => props.allowedTypes?.includes(opt.value))
    : allTypeOptions,
)

const isExamOnly = computed(
  () =>
    Boolean(props.allowedTypes?.length) &&
    (props.allowedTypes ?? []).every((t) => t === 'MIDTERM' || t === 'FINAL'),
)

const assignedClassroomIds = computed(
  () => new Set(props.assignments.map((a) => a.classroomId)),
)

const gradeOptions = computed(() => {
  const grades = new Map<
    string,
    { value: string; label: string; level: number }
  >()
  for (const classroom of props.classrooms) {
    if (!assignedClassroomIds.value.has(classroom.id)) continue
    const id = gradeIdOf(classroom)
    if (!id || grades.has(id)) continue
    const label = gradeText(
      classroom.grade?.name ?? classroom.classroomLevel?.name,
    )
    const level = classroom.grade?.level ?? classroom.classroomLevel?.level ?? 0
    grades.set(id, { value: id, label, level })
  }
  return [...grades.values()]
    .sort((a, b) => a.level - b.level || a.label.localeCompare(b.label, 'id'))
    .map(({ value, label }) => ({ value, label }))
})

function gradeIdForClassroom(classroomId: string | null): string | null {
  if (!classroomId) {
    return gradeOptions.value.length === 1 ? gradeOptions.value[0].value : null
  }
  const classroom = props.classrooms.find((c) => c.id === classroomId)
  return classroom ? gradeIdOf(classroom) || null : null
}

const itemForm = useAssessmentItemForm({
  assignments: () => props.assignments,
  gradeIdForClassroom,
  initialClassroomId: () => props.initialClassroomId,
  initialSubjectId: () => props.initialSubjectId,
  editData: () => editData.value ?? null,
  isOpen: () => props.open,
  defaultType: () => props.defaultType ?? props.allowedTypes?.[0] ?? 'DAILY',
  onSuccess: () => {
    emit('save-success')
    open.value = false
  },
})

const classroomOptions = computed(() => {
  const gradeId = itemForm.form.values.gradeId
  return props.classrooms
    .filter(
      (c) =>
        assignedClassroomIds.value.has(c.id) &&
        (!gradeId || gradeIdOf(c) === gradeId),
    )
    .map((c) => ({ value: c.id, label: c.code ?? c.name ?? '-' }))
})

const subjectOptions = computed(() => {
  const classroomId = itemForm.form.values.classroomId
  const allowed = new Set(
    props.assignments
      .filter((a) => !classroomId || a.classroomId === classroomId)
      .map((a) => a.subjectId),
  )
  return props.subjects
    .filter((s) => allowed.has(s.id))
    .map((s) => ({ value: s.id, label: s.name }))
})

function handleGradeChange() {
  itemForm.form.setFieldValue('classroomId', '')
  itemForm.form.setFieldValue('subjectId', '')
}

function handleClassroomChange() {
  itemForm.form.setFieldValue('subjectId', '')
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{
            itemForm.isEditing.value
              ? isExamOnly
                ? 'Ubah Ujian'
                : 'Ubah Tugas'
              : isExamOnly
                ? 'Tambah Ujian'
                : 'Tambah Tugas'
          }}
        </DialogTitle>
        <DialogDescription>
          Lengkapi informasi {{ isExamOnly ? 'ujian' : 'tugas' }} penilaian di
          bawah ini.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <form
          id="assessment-item-form"
          class="space-y-4"
          @submit.prevent="itemForm.onSubmit"
        >
          <AssessmentItemFormFields
            :is-editing="itemForm.isEditing.value"
            :is-exam-only="isExamOnly"
            :show-rename-warning="itemForm.showRenameWarning.value"
            :form-error="itemForm.formError.value"
            :grade-options="gradeOptions"
            :classroom-options="classroomOptions"
            :subject-options="subjectOptions"
            :type-options="typeOptions"
            @grade-change="handleGradeChange"
            @classroom-change="handleClassroomChange"
          />
        </form>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="itemForm.isSaving.value"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="assessment-item-form"
          :disabled="itemForm.isSaving.value"
        >
          <Loader2
            v-if="itemForm.isSaving.value"
            class="size-4 animate-spin"
          />
          {{ itemForm.isSaving.value ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
