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
import {
  titleFormSchema,
  toCreateTitleInput,
  toUpdateTitleInput,
} from '../schemas/catalogSchemas'
import type {
  BookCategory,
  BookTitle,
  CreateTitleInput,
  UpdateTitleInput,
} from '../types'
import TitleFormFields from './TitleFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: BookTitle | null
  categories: readonly BookCategory[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateTitleInput]
  update: [payload: { id: string; data: UpdateTitleInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: titleFormSchema,
  initialValues: {
    categoryId: '',
    title: '',
    author: '',
    publisher: '',
    publishYear: null as number | null,
    isbn: '',
    ddcCode: '',
    shelfLocation: '',
    language: 'id',
    description: '',
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        categoryId: editing?.categoryId ?? '',
        title: editing?.title ?? '',
        author: editing?.author ?? '',
        publisher: editing?.publisher ?? '',
        publishYear: editing?.publishYear ?? null,
        isbn: editing?.isbn ?? '',
        ddcCode: editing?.ddcCode ?? '',
        shelfLocation: editing?.shelfLocation ?? '',
        language: editing?.language ?? 'id',
        description: editing?.description ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', { id: props.editing.id, data: toUpdateTitleInput(form) })
    return
  }
  emit('create', toCreateTitleInput(form))
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Judul Buku' : 'Tambah Judul Buku' }}
        </DialogTitle>
        <DialogDescription>
          Kelola informasi bibliografi judul buku koleksi perpustakaan.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <TitleFormFields
            :categories="categories"
            :disabled="submitting"
          />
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
