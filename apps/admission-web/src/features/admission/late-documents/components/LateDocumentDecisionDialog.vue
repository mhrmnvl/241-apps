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
import type { LateDocumentRowDto } from '../types'

const props = defineProps<{
  row: LateDocumentRowDto | null
  saving: boolean
}>()

const emit = defineEmits<{
  close: []
  approve: []
  reject: [note: string]
  openFile: []
}>()

const schema = z.object({
  reason: z
    .string()
    .trim()
    .min(1, 'Alasan penolakan wajib diisi.')
    .max(500, 'Alasan penolakan maksimal 500 karakter.'),
})

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(schema),
  initialValues: { reason: '' },
})

watch(
  () => props.row,
  () => {
    resetForm({ values: { reason: '' } })
  },
)

const handleReject = handleSubmit((parsed) => {
  emit('reject', parsed.reason)
})
</script>

<template>
  <Dialog
    :open="Boolean(row)"
    :busy="saving"
    @update:open="(open) => !open && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Periksa {{ row?.documentTypeName }}</DialogTitle>
        <DialogDescription>
          {{ row?.applicantName }} · {{ row?.registrationNumber }}
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <Button
          type="button"
          variant="outline"
          data-test="open-file"
          @click="emit('openFile')"
        >
          Lihat berkas
        </Button>
        <AdmissionField
          v-slot="{ componentField }"
          name="reason"
          label="Alasan penolakan (wajib jika menolak)"
        >
          <FormControl>
            <Textarea
              v-bind="componentField"
              rows="3"
              maxlength="500"
              :disabled="saving"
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
          variant="destructive"
          data-test="reject"
          :disabled="saving"
          @click="handleReject"
        >
          Tolak
        </Button>
        <Button
          type="button"
          data-test="approve"
          :disabled="saving"
          @click="emit('approve')"
        >
          Setujui
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
