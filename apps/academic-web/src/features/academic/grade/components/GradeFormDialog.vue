<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { gradeFormSchema, initialGradeFormValues } from '../schemas/gradeSchema'
import type { GradeFormValues } from '../schemas/gradeSchema'
import type { Grade } from '../types'
import GradeCurriculumAssignments from './GradeCurriculumAssignments.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    editData?: Grade | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: GradeFormValues]
}>()

const isEditing = computed(() => Boolean(props.editData))
const assignments = ref<InstanceType<typeof GradeCurriculumAssignments> | null>(
  null,
)
const savingAssignments = ref(false)
const busy = computed(() => props.submitting || savingAssignments.value)

const { handleSubmit, resetForm } = useForm({
  validationSchema: gradeFormSchema,
  initialValues: initialGradeFormValues(),
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    resetForm({ values: initialGradeFormValues(data) })
  },
  { immediate: true },
)

const onSubmit = handleSubmit(async (submitted) => {
  if (busy.value) return
  savingAssignments.value = true
  try {
    if (assignments.value && !(await assignments.value.saveAssignments()))
      return
    emit('submit', submitted)
  } finally {
    savingAssignments.value = false
  }
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="isEditing ? 'Ubah Tingkat Kelas' : 'Tambah Tingkat Kelas'"
    description="Kelola data tingkat kelas dan penetapan kurikulumnya."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="busy"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="level"
      label="Tingkat"
      required
    >
      <FormControl>
        <Input
          type="number"
          min="1"
          max="15"
          v-bind="componentField"
          :disabled="busy"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Tingkat"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="busy"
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
        :model-value="value ? 'true' : 'false'"
        :disabled="busy"
        @update:model-value="(val) => handleChange(val === 'true')"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih status" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="true">Aktif</SelectItem>
          <SelectItem value="false">Nonaktif</SelectItem>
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

    <GradeCurriculumAssignments
      v-if="editData"
      ref="assignments"
      :saving="busy"
      :grade-id="editData.id"
      :open="open"
    />
  </FormDialog>
</template>
