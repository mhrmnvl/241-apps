<script setup lang="ts">
import { watch } from 'vue'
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
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { revokeCredentialTypedSchema } from '../schemas/credentialSchema'
import type { Credential } from '../types'

const props = defineProps<{
  open: boolean
  credential: Credential | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: [payload: { id: string; reason: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: revokeCredentialTypedSchema,
  initialValues: { reason: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) resetForm({ values: { reason: '' } })
  },
)

const onSubmit = handleSubmit((values) => {
  if (!props.credential) return
  emit('confirm', { id: props.credential.id, reason: values.reason })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Cabut Kartu Presensi</DialogTitle>
        <DialogDescription>
          Tuliskan alasan pencabutan kartu untuk
          {{
            credential?.holder.displayName ??
            credential?.holder.identifier ??
            '-'
          }}.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="reason"
            label="Alasan Pencabutan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
                placeholder="Mis. kartu hilang atau rusak"
                :disabled="isSaving"
              />
            </FormControl>
          </FloatingField>
        </DialogBody>

        <DialogFooter standard>
          <Button
            type="button"
            variant="outline"
            :disabled="isSaving"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            variant="destructive"
            :disabled="isSaving"
          >
            Cabut Kartu
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
