<script setup lang="ts">
import { AlertCircle, Loader2 } from '@lucide/vue'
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
import type { AcademicYear } from '@/features/academic/academic-year'
import type { Grade } from '@/features/academic/grade'
import { useClassroomForm } from '../composables/useClassroomForm'
import type { ClassroomFormValues } from '../schemas/classroomSchemas'
import type { Classroom } from '../types'
import ClassroomFormFields from './ClassroomFormFields.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    academicYears: AcademicYear[]
    grades: Grade[]
    editData?: Classroom | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: ClassroomFormValues]
}>()

const { isEditing, showConfirmAlert, onSubmit, confirmSave } = useClassroomForm(
  {
    open: () => props.open,
    academicYears: () => props.academicYears,
    editData: () => props.editData,
    onSubmitValues: (values) => emit('submit', values),
  },
)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEditing ? 'Edit Kelas' : 'Tambah Kelas Baru' }}
        </DialogTitle>
        <DialogDescription>
          Lengkapi informasi tingkat, kode, kapasitas, dan status kelas.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <ClassroomFormFields
            :academic-years="academicYears"
            :grades="grades"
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
            :disabled="submitting"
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
          Apakah Anda yakin ingin menyimpan perubahan pada data kelas ini?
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
