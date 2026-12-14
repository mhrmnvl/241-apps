<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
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
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import type { AcademicYear } from '@/features/academic/academic-year'
import type { StudentRosterItem } from '@/features/academic/shared/roster/rosterApi'
import { studentGraduationFormSchema } from '../schemas/graduationSchema'
import type {
  CreateStudentGraduationPayload,
  StudentGraduation,
} from '../types'
import StudentGraduationFormFields from './StudentGraduationFormFields.vue'

const props = defineProps<{
  open: boolean
  formError: string | null
  isSaving: boolean
  editData?: StudentGraduation | null
  students: StudentRosterItem[]
  academicYears: AcademicYear[]
  canReadStudents: boolean
  canReadAcademicYears: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [data: CreateStudentGraduationPayload]
}>()

const isEditing = computed(() => Boolean(props.editData))
const showConfirmAlert = ref(false)
const pendingPayload = ref<CreateStudentGraduationPayload | null>(null)

const open = computed({
  get: () => props.open,
  set: (v: boolean) => emit('update:open', v),
})

const studentOptions = computed<ComboboxOption[]>(() =>
  props.students.map((s) => ({
    value: s.id,
    label: `${s.nis} - ${s.user.profile?.name ?? '-'}`,
  })),
)

const academicYearOptions = computed<ComboboxOption[]>(() =>
  props.academicYears.map((ay) => ({
    value: ay.id,
    label: `${ay.name}${ay.isActive ? ' (Aktif)' : ''}`,
  })),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(studentGraduationFormSchema),
  initialValues: {
    studentId: '',
    academicYearId: '',
    graduationDate: '',
    certificateNo: '',
    note: '',
  },
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    if (data) {
      resetForm({
        values: {
          studentId: data.studentId,
          academicYearId: data.academicYearId,
          graduationDate: data.graduationDate?.slice(0, 10) ?? '',
          certificateNo: data.certificateNo ?? '',
          note: data.note ?? '',
        },
      })
    } else {
      resetForm()
    }
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  const payload: CreateStudentGraduationPayload = {
    studentId: values.studentId,
    academicYearId: values.academicYearId,
    graduationDate: values.graduationDate || null,
    certificateNo: values.certificateNo || null,
    note: values.note || null,
  }
  if (isEditing.value) {
    pendingPayload.value = payload
    showConfirmAlert.value = true
  } else {
    emit('save', payload)
  }
})

function confirmSave() {
  showConfirmAlert.value = false
  if (pendingPayload.value) {
    emit('save', pendingPayload.value)
    pendingPayload.value = null
  }
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEditing ? 'Edit Data Kelulusan' : 'Tambah Data Kelulusan' }}
        </DialogTitle>
        <DialogDescription>
          {{
            isEditing
              ? 'Perbarui data kelulusan dan nomor ijazah alumni.'
              : 'Catat data kelulusan siswa secara manual.'
          }}
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <form
          id="student-graduation-form"
          class="space-y-4"
          @submit.prevent="onSubmit"
        >
          <StudentGraduationFormFields
            :is-editing="isEditing"
            :form-error="formError"
            :can-read-students="canReadStudents"
            :can-read-academic-years="canReadAcademicYears"
            :student-options="studentOptions"
            :academic-year-options="academicYearOptions"
            :fallback-student-name="
              editData?.student?.user?.profile?.name ?? '-'
            "
            :fallback-academic-year-name="editData?.academicYear?.name ?? '-'"
          />
        </form>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="isSaving"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="student-graduation-form"
          :disabled="
            isSaving ||
            (!isEditing && (!canReadStudents || !canReadAcademicYears))
          "
        >
          {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <AlertDialog v-model:open="showConfirmAlert">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Simpan Perubahan?</AlertDialogTitle>
        <AlertDialogDescription>
          Apakah Anda yakin ingin menyimpan perubahan pada data kelulusan ini?
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Batal</AlertDialogCancel>
        <AlertDialogAction @click="confirmSave">Simpan</AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
