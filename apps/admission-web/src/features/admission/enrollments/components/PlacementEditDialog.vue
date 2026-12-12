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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { computed, ref, useId, watch } from 'vue'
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

const fieldId = useId()
const placementType = ref<string>('')
const placementGrade = ref<string>('')
const error = ref('')

watch(
  () => props.row,
  (row) => {
    placementType.value = row?.admissionType ?? ''
    placementGrade.value =
      props.grades.find((g) => g.level === row?.targetGradeLevel)?.id ?? ''
    error.value = ''
  },
)

const selectedGradeLevel = computed(
  () => props.grades.find((g) => g.id === placementGrade.value)?.level ?? null,
)

const gradeChangedWithNis = computed(
  () =>
    Boolean(props.row?.nis) &&
    selectedGradeLevel.value !== null &&
    selectedGradeLevel.value !== props.row?.targetGradeLevel,
)

function submit(): void {
  if (
    (placementType.value !== 'NEW' && placementType.value !== 'TRANSFER') ||
    !placementGrade.value
  ) {
    error.value = 'Jenis dan tingkat kelas wajib dipilih'
    return
  }
  emit('save', {
    admissionType: placementType.value,
    targetGradeId: placementGrade.value,
  })
}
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
        @submit.prevent="submit"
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

          <FloatingLabelField
            label="Jenis Pendaftaran"
            :for="`${fieldId}-type`"
            floating
          >
            <Select v-model="placementType">
              <SelectTrigger
                :id="`${fieldId}-type`"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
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
          </FloatingLabelField>

          <FloatingLabelField
            label="Tingkat Kelas"
            :for="`${fieldId}-grade`"
            floating
          >
            <Select v-model="placementGrade">
              <SelectTrigger
                :id="`${fieldId}-grade`"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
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
          </FloatingLabelField>

          <p
            v-if="error"
            class="text-control text-destructive"
          >
            {{ error }}
          </p>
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
