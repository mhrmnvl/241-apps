<script setup lang="ts">
import { computed, ref, watch } from 'vue'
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
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  curriculumSubjectFormSchema,
  initialCurriculumSubjectFormValues,
} from '../schemas/curriculumSubjectSchema'
import type { CurriculumSubjectFormValues } from '../schemas/curriculumSubjectSchema'
import type { CurriculumSubject } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    editData?: CurriculumSubject | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: CurriculumSubjectFormValues]
}>()

const showConfirmAlert = ref(false)
const pendingValues = ref<CurriculumSubjectFormValues | null>(null)
const isEditing = computed(() => Boolean(props.editData))

const subjectDisplay = computed(() => {
  const subject = props.editData?.subject
  if (!subject) return ''
  return subject.code ? `${subject.name} (${subject.code})` : subject.name
})

const { handleSubmit, resetForm } = useForm({
  validationSchema: curriculumSubjectFormSchema,
  initialValues: initialCurriculumSubjectFormValues(),
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    showConfirmAlert.value = false
    pendingValues.value = null
    resetForm({ values: initialCurriculumSubjectFormValues(data) })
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
        <DialogTitle>Edit Mata Pelajaran Kurikulum</DialogTitle>
        <DialogDescription>
          Perbarui jam per minggu dan KKM mata pelajaran kurikulum.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            name="subjectId"
            label="Mata Pelajaran"
            always-float
          >
            <FormControl>
              <Input
                :model-value="subjectDisplay"
                disabled
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="hoursPerWeek"
            label="Jam per Minggu"
            required
          >
            <FormControl>
              <Input
                type="number"
                min="1"
                max="10"
                v-bind="componentField"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="passingScore"
            label="KKM"
            required
          >
            <div class="space-y-1.5">
              <FormControl>
                <Input
                  type="number"
                  min="0"
                  max="100"
                  v-bind="componentField"
                  :disabled="submitting"
                />
              </FormControl>
              <p class="text-xs text-muted-foreground">
                Batas nilai tuntas untuk mata pelajaran ini di kurikulum ini.
                Menentukan juga predikat A/B/C/D di rapor, predikat D selalu di
                bawah angka ini. Guru dapat menaikkan atau menurunkannya untuk
                kelas yang diampunya lewat Penugasan Mengajar.
              </p>
            </div>
          </FloatingField>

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
          Apakah Anda yakin ingin menyimpan perubahan pada mata pelajaran
          kurikulum ini?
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
