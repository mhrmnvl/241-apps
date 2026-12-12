<script setup lang="ts">
import { watch } from 'vue'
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
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { categoryFormSchema } from '../schemas/taxonomySchemas'
import type {
  CreateCategoryInput,
  PostCategory,
  UpdateCategoryInput,
} from '../types'

const props = defineProps<{
  open: boolean
  editing: PostCategory | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateCategoryInput]
  update: [payload: { id: string; data: UpdateCategoryInput }]
}>()

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: categoryFormSchema,
  initialValues: {
    name: '',
    slug: '',
    description: '',
    displayOrder: 0,
    isActive: true,
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        name: editing?.name ?? '',
        slug: editing?.slug ?? '',
        description: editing?.description ?? '',
        displayOrder: editing?.displayOrder ?? 0,
        isActive: editing?.isActive ?? true,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const slug = form.slug.trim()
  const description = form.description.trim()
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: {
        name: form.name.trim(),
        ...(slug ? { slug } : {}),
        description: description || null,
        displayOrder: form.displayOrder,
        isActive: form.isActive,
      },
    })
    return
  }
  emit('create', {
    name: form.name.trim(),
    ...(slug ? { slug } : {}),
    ...(description ? { description } : {}),
    displayOrder: form.displayOrder,
    isActive: form.isActive,
  })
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
          {{ editing ? 'Ubah Kategori' : 'Tambah Kategori' }}
        </DialogTitle>
        <DialogDescription>
          Atur nama, urutan tampilan, dan status aktif kategori konten portal.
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

          <FloatingField
            v-slot="{ componentField }"
            name="slug"
            label="Slug (opsional)"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                placeholder="Dibuat otomatis jika dikosongkan"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="description"
            label="Deskripsi (opsional)"
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="displayOrder"
            label="Urutan"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                type="number"
                min="0"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <div
            class="flex items-center justify-between rounded-md border px-3 py-2"
          >
            <Label for="category-is-active">Kategori aktif</Label>
            <Switch
              id="category-is-active"
              :model-value="Boolean(values.isActive)"
              :disabled="submitting"
              @update:model-value="setFieldValue('isActive', Boolean($event))"
            />
          </div>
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
            {{ submitting ? 'Menyimpan…' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
