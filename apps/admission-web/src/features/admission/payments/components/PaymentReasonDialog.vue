<script setup lang="ts">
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
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { watch } from 'vue'
import * as z from 'zod'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import type { PaymentQueueRowDto } from '../types'

const props = defineProps<{
  kind: 'reject' | 'cancel' | null
  row: PaymentQueueRowDto | null
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: [note: string]
}>()

const schema = z.object({
  note: z
    .string()
    .trim()
    .min(1, 'Alasan wajib diisi.')
    .max(500, 'Alasan maksimal 500 karakter.'),
})

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(schema),
  initialValues: { note: '' },
})

watch(
  () => props.kind,
  (next) => {
    if (!next) return
    resetForm({ values: { note: '' } })
  },
)

const onSubmit = handleSubmit((parsed) => {
  emit('confirm', parsed.note)
})
</script>

<template>
  <Dialog
    :open="kind !== null"
    @update:open="!$event && emit('close')"
  >
    <DialogContent
      v-if="kind && row"
      size="md"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{
            kind === 'reject'
              ? 'Tolak Pembayaran'
              : 'Batalkan Verifikasi Pembayaran'
          }}
        </DialogTitle>
        <DialogDescription>
          {{ row.applicantName }} · {{ row.registrationNumber }}
        </DialogDescription>
      </DialogHeader>

      <form
        id="payment-reason-form"
        class="flex min-h-0 flex-1 flex-col"
        novalidate
        @submit.prevent="onSubmit"
      >
        <DialogBody>
          <AdmissionField
            v-slot="{ componentField }"
            name="note"
            label="Alasan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
                maxlength="500"
                :disabled="acting"
              />
            </FormControl>
          </AdmissionField>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="acting"
            @click="emit('close')"
          >
            Batal
          </Button>
          <Button
            type="submit"
            variant="destructive"
            :disabled="acting"
          >
            {{ acting ? 'Memproses…' : 'Konfirmasi' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
