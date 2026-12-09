<script setup lang="ts">
import { watch } from 'vue'
import { AlertTriangle } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
import { voidLetterSchema } from '../schemas/outgoingSchemas'
import type { OutgoingLetter } from '../types'

const props = defineProps<{
  open: boolean
  letter: OutgoingLetter | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; voidReason: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: voidLetterSchema,
  initialValues: {
    voidReason: '',
  },
})

watch(
  () => [props.open, props.letter] as const,
  ([isOpen]) => {
    if (!isOpen) return
    resetForm({ values: { voidReason: '' } })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.letter) return
  emit('submit', {
    id: props.letter.id,
    voidReason: form.voidReason.trim(),
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="void-letter-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Batalkan Surat Keluar (Void)</DialogTitle>
        <DialogDescription>
          Surat yang dibatalkan akan menandai nomor sebagai tidak terpakai dan
          tidak dapat diubah kembali.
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

          <Alert class="border-warning/30 bg-warning/10 text-warning">
            <AlertTriangle class="size-4" />
            <AlertTitle>Nomor tidak digunakan ulang</AlertTitle>
            <AlertDescription>
              Nomor surat
              <span class="font-semibold tabular-nums">
                {{ letter?.letterNumber || '-' }}
              </span>
              tetap tercatat pada log penomoran sebagai dibatalkan.
            </AlertDescription>
          </Alert>

          <FloatingField
            v-slot="{ componentField }"
            name="voidReason"
            label="Alasan Pembatalan"
            required
            always-float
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
            variant="destructive"
            :disabled="submitting"
          >
            {{ submitting ? 'Membatalkan...' : 'Batalkan Surat' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
