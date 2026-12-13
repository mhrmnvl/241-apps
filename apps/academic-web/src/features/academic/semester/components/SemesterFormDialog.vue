<script setup lang="ts">
import { computed, watch } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { SemesterType } from '@/features/academic/semester-type'
import {
  initialSemesterFormValues,
  resolveDefaultAcademicYearId,
  semesterFormSchema,
} from '../schemas/semesterSchema'
import type { SemesterFormValues } from '../schemas/semesterSchema'
import type { AcademicYearRef, Semester } from '../types'
import { formatSemesterTypeLabel } from './semesterColumns'
import SemesterDateFields from './SemesterDateFields.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    academicYears: AcademicYearRef[]
    semesterTypes: SemesterType[]
    canReadSemesterTypes: boolean
    editData?: Semester | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: SemesterFormValues]
}>()

const isEditing = computed(() => Boolean(props.editData))

const selectableTypes = computed(() => {
  if (props.semesterTypes.length > 0) return props.semesterTypes
  if (props.editData) {
    return [
      {
        id: props.editData.type.id,
        name: props.editData.type.name,
        sequence: props.editData.type.sequence,
        isActive: true,
      },
    ]
  }
  return []
})

const { values, handleSubmit, resetForm, setFieldValue } = useForm({
  validationSchema: semesterFormSchema,
  initialValues: initialSemesterFormValues(null, []),
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    resetForm({ values: initialSemesterFormValues(data, props.academicYears) })
  },
  { immediate: true },
)

watch(
  () => props.academicYears,
  (years) => {
    if (!props.open || props.editData || values.academicYearId) return
    if (years.length > 0) {
      setFieldValue(
        'academicYearId',
        resolveDefaultAcademicYearId(years),
        false,
      )
    }
  },
)

const onSubmit = handleSubmit((submitted) => {
  emit('submit', submitted)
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
          {{ isEditing ? 'Ubah Semester' : 'Tambah Semester' }}
        </DialogTitle>
        <DialogDescription>
          Lengkapi informasi periode semester di bawah ini.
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
              :disabled="submitting || isEditing"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih tahun ajaran" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="ay in academicYears"
                  :key="ay.id"
                  :value="ay.id"
                >
                  {{ ay.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <Alert
            v-if="!canReadSemesterTypes"
            role="status"
            data-testid="semester-type-permission-notice"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>
              Daftar tipe semester tidak dapat dimuat karena akun Anda tidak
              memiliki izin membaca tipe kalender/semester. Hubungi
              administrator untuk mengakses pilihan tipe semester.
            </AlertDescription>
          </Alert>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="typeId"
            label="Tipe Semester"
            required
          >
            <Select
              :model-value="typeof value === 'string' ? value : ''"
              :disabled="submitting || selectableTypes.length === 0"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih tipe semester" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="type in selectableTypes"
                  :key="type.id"
                  :value="type.id"
                >
                  {{ formatSemesterTypeLabel(type.name) }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <SemesterDateFields
            :start-date="values.startDate"
            :submitting="submitting"
          />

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
</template>
