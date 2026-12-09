<script setup lang="ts">
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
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
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { voidLetterSchema } from '../schemas/letterSchema'

const props = defineProps<{
  open: boolean
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [voidReason: string]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: voidLetterSchema,
  initialValues: { voidReason: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) resetForm({ values: { voidReason: '' } })
  },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', form.voidReason.trim())
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Batalkan Surat (Void)</DialogTitle>
        <DialogDescription>
          Surat yang dibatalkan tetap tersimpan dengan nomor aslinya sebagai
          riwayat audit dan tidak dapat diterbitkan ulang.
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

          <FloatingField
            v-slot="{ componentField }"
            name="voidReason"
            label="Alasan Pembatalan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
                maxlength="300"
                placeholder="Contoh: Jadwal pertemuan orang tua dijadwalkan ulang"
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
            Tutup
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
