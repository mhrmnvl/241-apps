<script setup lang="ts">
import { ConfirmDialog, FormDialog } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  academicYearFormSchema,
  initialAcademicYearFormValues,
} from '../schemas/academicYearSchema'
import type { AcademicYearFormValues } from '../schemas/academicYearSchema'
import type { AcademicYear } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    editData?: AcademicYear | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: AcademicYearFormValues]
}>()

const showConfirmAlert = ref(false)
const pendingValues = ref<AcademicYearFormValues | null>(null)
const isEditing = computed(() => Boolean(props.editData))

const { handleSubmit, resetForm } = useForm({
  validationSchema: academicYearFormSchema,
  initialValues: initialAcademicYearFormValues(),
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    showConfirmAlert.value = false
    pendingValues.value = null
    resetForm({ values: initialAcademicYearFormValues(data) })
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
    :title="isEditing ? 'Ubah Tahun Ajaran' : 'Tambah Tahun Ajaran'"
    description="Lengkapi data tahun ajaran madrasah di bawah ini."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Tahun Ajaran"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          placeholder="Contoh: 2026/2027"
          maxlength="50"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="startYear"
      label="Tahun Dimulai"
      required
    >
      <FormControl>
        <Input
          type="number"
          min="1900"
          max="2999"
          v-bind="componentField"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <p
      v-if="!isEditing"
      class="text-sm"
    >
      Tahun ajaran baru belum aktif. Buat semester dulu, lalu pilih Aktifkan.
    </p>

    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>
  </FormDialog>

  <ConfirmDialog
    v-model:open="showConfirmAlert"
    title="Simpan Perubahan?"
    description="Apakah Anda yakin ingin menyimpan perubahan pada data ini?"
    confirm-label="Simpan"
    :busy="submitting"
    @confirm="confirmSave"
  />
</template>
