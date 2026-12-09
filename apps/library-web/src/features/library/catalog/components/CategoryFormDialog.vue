<script setup lang="ts">
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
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
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { categoryFormSchema } from '../schemas/catalogSchemas'
import type {
  BookCategory,
  CreateCategoryInput,
  UpdateCategoryInput,
} from '../types'

const props = defineProps<{
  open: boolean
  editing: BookCategory | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateCategoryInput]
  update: [payload: { id: string; data: UpdateCategoryInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: categoryFormSchema,
  initialValues: { code: '', name: '' },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        code: editing?.code ?? '',
        name: editing?.name ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const payload = { code: form.code.trim(), name: form.name.trim() }
  if (props.editing) {
    emit('update', { id: props.editing.id, data: payload })
    return
  }
  emit('create', payload)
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
          {{ editing ? 'Ubah Kategori Buku' : 'Tambah Kategori Buku' }}
        </DialogTitle>
        <DialogDescription>
          Isi kode klasifikasi dan nama kategori buku perpustakaan.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-3">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <FloatingField
            v-slot="{ componentField }"
            name="code"
            label="Kode Kategori"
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
            label="Nama Kategori"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>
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
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
