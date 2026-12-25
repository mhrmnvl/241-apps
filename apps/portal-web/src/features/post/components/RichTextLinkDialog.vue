<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { watch } from 'vue'
import { z } from 'zod'

const props = defineProps<{ href: string }>()
const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ save: [href: string] }>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(z.object({ href: z.string().trim() })),
  initialValues: { href: '' },
})

watch(open, (isOpen) => {
  if (isOpen) resetForm({ values: { href: props.href } })
})

const onSubmit = handleSubmit((form) => {
  open.value = false
  emit('save', form.href)
})
</script>

<template>
  <FormDialog
    v-model:open="open"
    title="Tautan"
    description="Kosongkan alamat untuk menghapus tautan."
    submit-label="Simpan"
    submitting-label="Menyimpan…"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="href"
      label="Alamat tautan (https://…)"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          inputmode="url"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
