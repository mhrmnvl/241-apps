<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { ref, watch } from 'vue'
import * as z from 'zod'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { examPackageService } from '../services/examPackageService'

const props = defineProps<{
  open: boolean
  packageId: string
  title: string
}>()

const emit = defineEmits<{ 'update:open': [value: boolean]; renamed: [] }>()

const saving = ref(false)
const error = ref<string | null>(null)

const schema = toTypedSchema(
  z.object({
    title: z
      .string()
      .trim()
      .min(1, 'Judul wajib diisi')
      .max(200, 'Judul maksimal 200 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { title: props.title },
})

watch(
  () => [props.open, props.title] as const,
  ([open, title]) => {
    if (!open) return
    resetForm({ values: { title } })
    error.value = null
  },
)

const save = handleSubmit(async (values) => {
  if (saving.value) return
  saving.value = true
  error.value = null
  const result = await examPackageService.rename(props.packageId, values.title)
  saving.value = false
  if (!result.success) {
    error.value = result.error
    return
  }
  emit('renamed')
  emit('update:open', false)
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Ganti Judul"
    description="Ganti judul paket soal."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="saving"
    :error-message="error"
    @update:open="emit('update:open', $event)"
    @submit="save"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="title"
      label="Judul"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="200"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
