<script setup lang="ts">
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
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { computed, watch } from 'vue'
import * as z from 'zod'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import { ADMISSION_TYPE_LABELS } from '../../shared/constants'
import type { AdmissionGradeDto, AdmissionType } from '../../shared/types'
import type { EnrollmentRowDto } from '../types'

const props = defineProps<{
  row: EnrollmentRowDto | null
  grades: AdmissionGradeDto[]
  yearLocked: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  save: [payload: { admissionType: AdmissionType; targetGradeId: string }]
}>()

const schema = z.object({
  admissionType: z.enum(['NEW', 'TRANSFER'], {
    error: 'Jenis pendaftaran wajib dipilih.',
  }),
  targetGradeId: z.string().min(1, 'Tingkat kelas wajib dipilih.'),
})

const { values, handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(schema),
  initialValues: {
    admissionType: 'NEW' as AdmissionType,
    targetGradeId: '',
  },
})

watch(
  () => props.row,
  (row) => {
    resetForm({
      values: {
        admissionType: row?.admissionType ?? 'NEW',
        targetGradeId:
          props.grades.find((g) => g.level === row?.targetGradeLevel)?.id ?? '',
      },
    })
  },
)

const selectedGradeLevel = computed(
  () => props.grades.find((g) => g.id === values.targetGradeId)?.level ?? null,
)

const gradeChangedWithNis = computed(
  () =>
    Boolean(props.row?.nis) &&
    selectedGradeLevel.value !== null &&
    selectedGradeLevel.value !== props.row?.targetGradeLevel,
)

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}

const onSubmit = handleSubmit((parsed) => {
  emit('save', {
    admissionType: parsed.admissionType,
    targetGradeId: parsed.targetGradeId,
  })
})
</script>

<template>
  <Dialog
    :open="Boolean(row)"
    @update:open="(next) => !next && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Jenis dan tingkat kelas</DialogTitle>
        <DialogDescription>
          {{ row?.applicantName }}. Tingkat kelas menentukan dua digit tengah
          NIS.
        </DialogDescription>
      </DialogHeader>
      <form
        data-test="placement-form"
        class="flex min-h-0 flex-1 flex-col"
        novalidate
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="gradeChangedWithNis && yearLocked"
            variant="destructive"
          >
            <AlertDescription>
              NIS tahun ajaran ini sudah dikunci sehingga perubahan tingkat
              kelas tidak dapat dilakukan.
            </AlertDescription>
          </Alert>
          <Alert v-else-if="gradeChangedWithNis">
            <AlertDescription>
              Mengubah tingkat kelas akan mengosongkan NIS pendaftar ini agar
              disusun ulang sesuai tingkat baru.
            </AlertDescription>
          </Alert>

          <AdmissionField
            v-slot="{ value, handleChange }"
            name="admissionType"
            label="Jenis Pendaftaran"
            required
          >
            <Select
              :model-value="toStr(value)"
              :disabled="acting"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="(label, type) in ADMISSION_TYPE_LABELS"
                  :key="type"
                  :value="type"
                >
                  {{ label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </AdmissionField>

          <AdmissionField
            v-slot="{ value, handleChange }"
            name="targetGradeId"
            label="Tingkat Kelas"
            required
          >
            <Select
              :model-value="toStr(value)"
              :disabled="acting"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="grade in grades"
                  :key="grade.id"
                  :value="grade.id"
                >
                  {{ gradeText(grade.name ?? String(grade.level)) }}
                </SelectItem>
              </SelectContent>
            </Select>
          </AdmissionField>
        </DialogBody>
        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="acting"
            @click="emit('close')"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="acting || (gradeChangedWithNis && yearLocked)"
          >
            Simpan
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
