<script setup lang="ts">
import { AppCombobox, ConfirmDialog, FormDialog } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  initialSubjectFormValues,
  subjectFormSchema,
} from '../schemas/subjectSchema'
import type { SubjectFormValues } from '../schemas/subjectSchema'
import type { Subject, SubjectGroup } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    editData?: Subject | null
    groups: SubjectGroup[]
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: SubjectFormValues]
}>()

const showConfirmAlert = ref(false)
const pendingValues = ref<SubjectFormValues | null>(null)
const groupOptions = computed(() =>
  props.groups.map(({ id, name }) => ({ value: id, label: name })),
)
const isEditing = computed(() => Boolean(props.editData))

const { handleSubmit, resetForm } = useForm({
  validationSchema: subjectFormSchema,
  initialValues: initialSubjectFormValues(),
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    showConfirmAlert.value = false
    pendingValues.value = null
    resetForm({ values: initialSubjectFormValues(data) })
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
    :title="isEditing ? 'Ubah Mata Pelajaran' : 'Tambah Mata Pelajaran Baru'"
    description="Lengkapi kode, nama, dan kelompok mata pelajaran di bawah ini."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="code"
      label="Kode Mata Pelajaran"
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
      v-slot="{ componentField }"
      name="name"
      label="Nama Mata Pelajaran"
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
      name="groupId"
      label="Kelompok"
      always-float
    >
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="groupOptions"
          placeholder="Tanpa kelompok"
          search-placeholder="Cari kelompok..."
          empty-text="Kelompok tidak ditemukan."
          :disabled="submitting"
          @update:model-value="(id) => handleChange(id ?? '')"
        />
      </FormControl>
    </FloatingField>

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
    description="Apakah Anda yakin ingin menyimpan perubahan pada mata pelajaran ini?"
    confirm-label="Simpan"
    :busy="submitting"
    @confirm="confirmSave"
  />
</template>
