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
import { createCopyFormSchema } from '../schemas/catalogSchemas'
import type {
  AcquisitionSource,
  CopyCondition,
  CreateCopyInput,
} from '../types'
import CreateCopyFields from './CreateCopyFields.vue'

const props = defineProps<{
  open: boolean
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateCopyInput]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: createCopyFormSchema,
  initialValues: {
    copyCode: '',
    condition: 'GOOD' as CopyCondition,
    acquisitionSource: 'BOS' as AcquisitionSource,
    acquiredAt: '',
    notes: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        copyCode: '',
        condition: 'GOOD',
        acquisitionSource: 'BOS',
        acquiredAt: '',
        notes: '',
      },
    })
  },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', {
    copyCode: form.copyCode.trim(),
    condition: form.condition,
    acquisitionSource: form.acquisitionSource,
    acquiredAt: form.acquiredAt.trim() || null,
    notes: form.notes.trim() || null,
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
        <DialogTitle>Tambah Eksemplar Buku</DialogTitle>
        <DialogDescription>
          Catat kode inventaris, kondisi fisik, dan sumber perolehan eksemplar.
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

          <CreateCopyFields :disabled="submitting" />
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
