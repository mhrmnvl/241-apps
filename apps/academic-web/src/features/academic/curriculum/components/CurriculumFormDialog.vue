<script setup lang="ts">
import { AlertCircle, Loader2 } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useCurriculumForm } from '../composables/useCurriculumForm'
import type { CurriculumFormValues } from '../schemas/curriculumSchema'
import type { AcademicYearRef, Curriculum } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    academicYears: AcademicYearRef[]
    editData?: Curriculum | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: CurriculumFormValues]
}>()

const {
  isEditing,
  academicYearOptions,
  showConfirmAlert,
  onSubmit,
  confirmSave,
} = useCurriculumForm({
  open: () => props.open,
  academicYears: () => props.academicYears,
  editData: () => props.editData,
  onSubmitValues: (values) => emit('submit', values),
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEditing ? 'Edit Kurikulum' : 'Tambah Kurikulum Baru' }}
        </DialogTitle>
        <DialogDescription>
          Kelola data kurikulum pada tahun ajaran yang berlaku.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ value, handleChange }"
            name="academicYearId"
            label="Tahun Ajaran"
            required
          >
            <Select
              :model-value="typeof value === 'string' ? value : ''"
              disabled
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih tahun ajaran" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="opt in academicYearOptions"
                  :key="opt.value"
                  :value="opt.value"
                >
                  {{ opt.label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="name"
            label="Nama Kurikulum"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="isActive"
            label="Status"
            required
          >
            <Select
              :model-value="String(Boolean(value))"
              :disabled="submitting"
              @update:model-value="handleChange($event === 'true')"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih status" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem value="true">Aktif</SelectItem>
                <SelectItem value="false">Tidak Aktif</SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertCircle class="size-4" />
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
          Apakah Anda yakin ingin menyimpan perubahan pada data kurikulum ini?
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
