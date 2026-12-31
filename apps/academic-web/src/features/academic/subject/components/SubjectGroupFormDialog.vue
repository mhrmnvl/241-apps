<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { ref, watch } from 'vue'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useSubjectGroups } from '../composables/useSubjectGroups'
import { subjectGroupFormSchema } from '../schemas/subjectSchema'
import type { SubjectGroup } from '../types'

const props = defineProps<{ editData: SubjectGroup | null }>()
const open = defineModel<boolean>('open', { required: true })

const { isSavingGroup, saveGroup } = useSubjectGroups()
const errorMessage = ref<string | null>(null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: subjectGroupFormSchema,
  initialValues: { name: '' },
})

watch(
  open,
  (isOpen) => {
    if (!isOpen) return
    errorMessage.value = null
    resetForm({ values: { name: props.editData?.name ?? '' } })
  },
  { immediate: true },
)

const onSubmit = handleSubmit(async ({ name }) => {
  errorMessage.value = null
  try {
    await saveGroup(props.editData, name)
    open.value = false
  } catch (error: unknown) {
    errorMessage.value = readServiceError(error, 'Gagal menyimpan kelompok.')
  }
})
</script>

<template>
  <FormDialog
    v-model:open="open"
    :title="editData ? 'Ubah Kelompok Mapel' : 'Tambah Kelompok Mapel'"
    description="Nama kelompok tercetak di rapor dan tampil di situs."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="isSavingGroup"
    :error-message="errorMessage"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Kelompok"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="isSavingGroup"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
