<script setup lang="ts">
import { vDigits } from '@mts241alikhlash/ui'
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
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { computed, watch } from 'vue'
import * as z from 'zod'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import type { ApplicationDialogKind } from '../types'

const props = defineProps<{
  kind: ApplicationDialogKind
  acting: boolean
  initialNis?: string | null
  initialNisn?: string | null
}>()

const emit = defineEmits<{
  close: []
  confirmNote: [note: string]
  confirmEnroll: [payload: { nis?: string; nisn?: string }]
}>()

const TITLES: Record<Exclude<ApplicationDialogKind, null>, string> = {
  revision: 'Minta Revisi Pendaftar',
  reject: 'Tolak Pendaftaran',
  accept: 'Terima Pendaftar',
  enroll: 'Proses Menjadi Santri',
  'reject-doc': 'Tolak Berkas',
  'reject-payment': 'Tolak Pembayaran',
}

const noteRequired = computed(
  () =>
    props.kind === 'revision' ||
    props.kind === 'reject' ||
    props.kind === 'reject-doc' ||
    props.kind === 'reject-payment',
)

const isDestructive = computed(
  () =>
    props.kind === 'reject' ||
    props.kind === 'reject-doc' ||
    props.kind === 'reject-payment',
)

const schema = z
  .object({
    note: z.string().trim().max(500, 'Catatan maksimal 500 karakter.'),
    nis: z.string().trim().max(30, 'NIS maksimal 30 karakter.'),
    nisn: z
      .string()
      .trim()
      .refine(
        (v) => v === '' || /^\d{10}$/.test(v),
        'NISN harus terdiri dari 10 digit angka.',
      ),
  })
  .superRefine((data, ctx) => {
    if (props.kind !== 'enroll' && noteRequired.value && !data.note) {
      ctx.addIssue({
        code: 'custom',
        path: ['note'],
        message: 'Catatan wajib diisi.',
      })
    }
  })

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(schema),
  initialValues: { note: '', nis: '', nisn: '' },
})

watch(
  () => props.kind,
  (next) => {
    if (!next) return
    resetForm({
      values: {
        note: '',
        nis: props.initialNis ?? '',
        nisn: props.initialNisn ?? '',
      },
    })
  },
)

const onSubmit = handleSubmit((parsed) => {
  if (props.kind === 'enroll') {
    emit('confirmEnroll', {
      nis: parsed.nis || undefined,
      nisn: parsed.nisn || undefined,
    })
    return
  }
  emit('confirmNote', parsed.note)
})
</script>

<template>
  <Dialog
    :open="kind !== null"
    @update:open="!$event && emit('close')"
  >
    <DialogContent
      v-if="kind"
      size="md"
    >
      <DialogHeader standard>
        <DialogTitle>{{ TITLES[kind] }}</DialogTitle>
        <DialogDescription>
          {{
            kind === 'enroll'
              ? 'Masukkan NIS atau NISN jika ingin melengkapi sebelum pendaftaran santri.'
              : 'Isi catatan yang akan dicatat untuk pendaftar.'
          }}
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        novalidate
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-3">
          <template v-if="kind === 'enroll'">
            <AdmissionField
              v-slot="{ componentField }"
              name="nis"
              label="NIS (Opsional)"
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  maxlength="30"
                  :disabled="acting"
                />
              </FormControl>
            </AdmissionField>
            <AdmissionField
              v-slot="{ componentField }"
              name="nisn"
              label="NISN (Opsional)"
            >
              <FormControl>
                <Input
                  v-digits
                  v-bind="componentField"
                  inputmode="numeric"
                  maxlength="10"
                  :disabled="acting"
                />
              </FormControl>
            </AdmissionField>
          </template>

          <AdmissionField
            v-else
            v-slot="{ componentField }"
            name="note"
            :label="noteRequired ? 'Catatan / Alasan' : 'Catatan (Opsional)'"
            :required="noteRequired"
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
            :variant="isDestructive ? 'destructive' : 'default'"
            :disabled="acting"
          >
            {{ acting ? 'Memproses…' : 'Konfirmasi' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
