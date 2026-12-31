<script setup lang="ts">
import { ConfirmDialog, FormDialog } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { useForm } from '@mts241alikhlash/ui/form'
import type { Classroom } from '@/features/academic/classroom'
import type { Semester } from '@/features/academic/semester'
import type { EmployeeRosterItem } from '@/features/academic/shared/roster/rosterApi'
import {
  initialTeachingAssignmentFormValues,
  teachingAssignmentFormSchema,
} from '../schemas/teachingAssignmentSchema'
import type { TeachingAssignmentFormValues } from '../schemas/teachingAssignmentSchema'
import type { TeachingAssignment } from '../types'
import { useAssignableSubjects } from '../composables/useAssignableSubjects'
import TeachingAssignmentFormFields from './TeachingAssignmentFormFields.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    employees: EmployeeRosterItem[]
    canReadEmployees: boolean
    classrooms: Classroom[]
    semesters: Semester[]
    editData?: TeachingAssignment | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: TeachingAssignmentFormValues]
}>()

const showConfirmAlert = ref(false)
const pendingValues = ref<TeachingAssignmentFormValues | null>(null)
const isEditing = computed(() => Boolean(props.editData))
const locked = computed(() =>
  props.editData && !props.editData.canChangeScope ? props.editData : null,
)

const employeeOptions = computed<ComboboxOption[]>(() =>
  props.employees.map((emp) => ({
    value: emp.id,
    label: emp.name ?? emp.nip ?? emp.id,
  })),
)

const classroomOptions = computed<ComboboxOption[]>(() =>
  (locked.value ? [locked.value.classroom] : props.classrooms).map((cls) => ({
    value: cls.id,
    label: cls.code,
  })),
)

const semesterOptions = computed<ComboboxOption[]>(() => {
  const item = locked.value
  if (item) {
    const semester = props.semesters.find((sem) => sem.id === item.semesterId)
    const year = item.semester.academicYear.name
    return [
      {
        value: item.semesterId,
        label: semester ? `${semester.type.name} ${year}` : year,
      },
    ]
  }
  return props.semesters.map((sem) => ({
    value: sem.id,
    label: `${sem.type.name} ${sem.academicYear.name}`,
  }))
})

const fallbackEmployeeLabel = computed(
  () => props.editData?.employee?.user?.profile.name ?? '',
)

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: teachingAssignmentFormSchema,
  initialValues: initialTeachingAssignmentFormValues(),
})

const { subjects, ready, failed, blocked } = useAssignableSubjects(
  () => props.open && !locked.value,
  () =>
    props.semesters.find((semester) => semester.id === values.semesterId)
      ?.academicYearId ??
    (values.semesterId === props.editData?.semesterId
      ? props.editData?.semester.academicYear.id
      : undefined),
  () =>
    values.classroomIds.flatMap((id) => {
      const classroom =
        props.classrooms.find((item) => item.id === id) ??
        (props.editData?.classroomId === id
          ? props.editData.classroom
          : undefined)
      return classroom ? [classroom.gradeId] : []
    }),
)

const subjectOptions = computed<ComboboxOption[]>(() =>
  (locked.value ? [locked.value.subject] : subjects.value).map((sub) => ({
    value: sub.id,
    label: sub.code ? `${sub.name} (${sub.code})` : sub.name,
  })),
)

watch([subjects, ready], () => {
  if (
    props.open &&
    !locked.value &&
    ready.value &&
    values.subjectId &&
    !subjects.value.some((subject) => subject.id === values.subjectId)
  ) {
    setFieldValue('subjectId', '')
  }
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    showConfirmAlert.value = false
    pendingValues.value = null
    resetForm({ values: initialTeachingAssignmentFormValues(data) })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((submitted) => {
  if (isEditing.value) {
    pendingValues.value = submitted
    showConfirmAlert.value = true
    return
  }
  emit('submit', submitted)
})

function confirmSave() {
  showConfirmAlert.value = false
  if (pendingValues.value) emit('submit', pendingValues.value)
}
</script>

<template>
  <FormDialog
    :open="open"
    :title="isEditing ? 'Ubah Penugasan Mengajar' : 'Tambah Penugasan Mengajar'"
    :description="
      locked
        ? 'Untuk menjaga jadwal dan nilai siswa, buat penugasan baru jika kelas, mata pelajaran, atau semester berbeda.'
        : isEditing
          ? 'Perbarui informasi penugasan mengajar.'
          : 'Masukkan informasi penugasan mengajar yang baru.'
    "
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :submit-disabled="(!isEditing && !canReadEmployees) || (!locked && blocked)"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <TeachingAssignmentFormFields
      :is-editing="isEditing"
      :scope-locked="Boolean(locked)"
      :can-read-employees="canReadEmployees"
      :fallback-employee-label="fallbackEmployeeLabel"
      :employee-options="employeeOptions"
      :subject-options="subjectOptions"
      :classroom-options="classroomOptions"
      :semester-options="semesterOptions"
      :submitting="submitting"
    />
    <Alert
      v-if="errorMessage || (!locked && failed)"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{
        errorMessage ?? 'Daftar mata pelajaran gagal dimuat.'
      }}</AlertDescription>
    </Alert>
  </FormDialog>
  <ConfirmDialog
    v-model:open="showConfirmAlert"
    title="Simpan Perubahan?"
    description="Apakah Anda yakin ingin menyimpan perubahan pada penugasan mengajar ini?"
    confirm-label="Simpan"
    :busy="submitting"
    @confirm="confirmSave"
  />
</template>
