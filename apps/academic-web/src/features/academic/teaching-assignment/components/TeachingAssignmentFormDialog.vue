<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
import { useForm } from '@mts241alikhlash/ui/form'
import type { Classroom } from '@/features/academic/classroom'
import type { Semester } from '@/features/academic/semester'
import type { EmployeeRosterItem } from '@/features/academic/shared/roster/rosterApi'
import {
  initialTeachingAssignmentFormValues,
  teachingAssignmentFormSchema,
} from '../schemas/teachingAssignmentSchema'
import type { TeachingAssignmentFormValues } from '../schemas/teachingAssignmentSchema'
import type {
  TeachingAssignment,
  TeachingAssignmentSubjectOption,
} from '../types'
import TeachingAssignmentFormFields from './TeachingAssignmentFormFields.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    employees: EmployeeRosterItem[]
    canReadEmployees: boolean
    subjects: TeachingAssignmentSubjectOption[]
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

const employeeOptions = computed<ComboboxOption[]>(() =>
  props.employees.map((emp) => ({
    value: emp.id,
    label: emp.user?.profile?.name ?? emp.nip ?? emp.id,
  })),
)

const subjectOptions = computed<ComboboxOption[]>(() =>
  props.subjects.map((sub) => ({
    value: sub.id,
    label: sub.code ? `${sub.name} (${sub.code})` : sub.name,
  })),
)

const classroomOptions = computed<ComboboxOption[]>(() =>
  props.classrooms.map((cls) => ({
    value: cls.id,
    label: cls.code,
  })),
)

const semesterOptions = computed<ComboboxOption[]>(() =>
  props.semesters.map((sem) => ({
    value: sem.id,
    label:
      `${sem.type.name === 'ODD' ? 'Ganjil' : 'Genap'} ${sem.academicYear.name}`.trim(),
  })),
)

const fallbackEmployeeLabel = computed(
  () => props.editData?.employee?.user?.profile.name ?? '',
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: teachingAssignmentFormSchema,
  initialValues: initialTeachingAssignmentFormValues(),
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{
            isEditing ? 'Edit Penugasan Mengajar' : 'Tambah Penugasan Mengajar'
          }}
        </DialogTitle>
        <DialogDescription>
          {{
            isEditing
              ? 'Perbarui informasi penugasan mengajar.'
              : 'Masukkan informasi penugasan mengajar yang baru.'
          }}
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <TeachingAssignmentFormFields
            :is-editing="isEditing"
            :can-read-employees="canReadEmployees"
            :fallback-employee-label="fallbackEmployeeLabel"
            :employee-options="employeeOptions"
            :subject-options="subjectOptions"
            :classroom-options="classroomOptions"
            :semester-options="semesterOptions"
            :submitting="submitting"
          />

          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertCircle class="size-4" />
            <AlertTitle>Kesalahan Sistem</AlertTitle>
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting || (!isEditing && !canReadEmployees)"
          >
            <Loader2
              v-if="submitting"
              class="size-4 animate-spin"
            />
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>

  <AlertDialog v-model:open="showConfirmAlert">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Simpan Perubahan?</AlertDialogTitle>
        <AlertDialogDescription>
          Apakah Anda yakin ingin menyimpan perubahan pada penugasan mengajar
          ini?
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel
          :disabled="submitting"
          @click="showConfirmAlert = false"
        >
          Batal
        </AlertDialogCancel>
        <AlertDialogAction
          :disabled="submitting"
          @click="confirmSave"
        >
          Simpan
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
