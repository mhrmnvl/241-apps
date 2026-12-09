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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { COPY_CONDITION_LABELS, COPY_STATUS_LABELS } from '@/shared/labels'
import {
  toUpdateCopyInput,
  updateCopyFormSchema,
} from '../schemas/catalogSchemas'
import type { BookCopy, CopyCondition, UpdateCopyInput } from '../types'

const EDITABLE_STATUSES = ['AVAILABLE', 'MAINTENANCE', 'RETIRED'] as const
type EditableStatus = (typeof EDITABLE_STATUSES)[number]

const props = defineProps<{
  open: boolean
  copy: BookCopy | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; data: UpdateCopyInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: updateCopyFormSchema,
  initialValues: {
    condition: 'GOOD' as CopyCondition,
    status: 'AVAILABLE' as EditableStatus,
    notes: '',
  },
})

function asEditableStatus(status: BookCopy['status']): EditableStatus {
  return status === 'MAINTENANCE' || status === 'RETIRED' ? status : 'AVAILABLE'
}

watch(
  () => [props.open, props.copy] as const,
  ([isOpen, copy]) => {
    if (!isOpen || !copy) return
    resetForm({
      values: {
        condition: copy.condition,
        status: asEditableStatus(copy.status),
        notes: copy.notes ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.copy) return
  emit('submit', { id: props.copy.id, data: toUpdateCopyInput(form) })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Ubah Eksemplar {{ copy?.copyCode ?? '' }}</DialogTitle>
        <DialogDescription>
          Perbarui kondisi, status non-pinjam, atau catatan eksemplar buku.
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
            v-slot="{ value, handleChange }"
            name="condition"
            label="Kondisi"
            required
          >
            <Select
              :model-value="value"
              :disabled="submitting"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="(label, key) in COPY_CONDITION_LABELS"
                  :key="key"
                  :value="key"
                >
                  {{ label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="status"
            label="Status"
            required
          >
            <Select
              :model-value="value"
              :disabled="submitting"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="key in EDITABLE_STATUSES"
                  :key="key"
                  :value="key"
                >
                  {{ COPY_STATUS_LABELS[key] }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="notes"
            label="Catatan"
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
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
