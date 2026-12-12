<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { computed, ref, useId, watch } from 'vue'
import { vDigits } from '@/shared/vDigits'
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

const id = useId()
const note = ref('')
const noteError = ref('')
const nis = ref('')
const nisn = ref('')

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

watch(
  () => props.kind,
  (next) => {
    if (!next) return
    note.value = ''
    noteError.value = ''
    nis.value = props.initialNis ?? ''
    nisn.value = props.initialNisn ?? ''
  },
)

function submit(): void {
  if (props.kind === 'enroll') {
    emit('confirmEnroll', {
      nis: nis.value.trim() || undefined,
      nisn: nisn.value.trim() || undefined,
    })
    return
  }
  const trimmed = note.value.trim()
  if (noteRequired.value && !trimmed) {
    noteError.value = 'Catatan wajib diisi.'
    return
  }
  emit('confirmNote', trimmed)
}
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

      <div class="dialog-body space-y-3">
        <template v-if="kind === 'enroll'">
          <FloatingLabelField
            label="NIS (Opsional)"
            :for="`${id}-nis`"
            :floating="Boolean(nis)"
          >
            <Input
              :id="`${id}-nis`"
              v-model="nis"
              maxlength="30"
              :disabled="acting"
            />
          </FloatingLabelField>
          <FloatingLabelField
            label="NISN (Opsional)"
            :for="`${id}-nisn`"
            :floating="Boolean(nisn)"
          >
            <Input
              :id="`${id}-nisn`"
              v-model="nisn"
              v-digits
              inputmode="numeric"
              maxlength="10"
              :disabled="acting"
            />
          </FloatingLabelField>
        </template>

        <FloatingLabelField
          v-else
          :label="noteRequired ? 'Catatan / Alasan' : 'Catatan (Opsional)'"
          :for="`${id}-note`"
          :required="noteRequired"
          :error="noteError || undefined"
          floating
        >
          <Textarea
            :id="`${id}-note`"
            v-model="note"
            rows="3"
            maxlength="500"
            :disabled="acting"
          />
        </FloatingLabelField>
      </div>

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
          type="button"
          :variant="
            kind === 'reject' ||
            kind === 'reject-doc' ||
            kind === 'reject-payment'
              ? 'destructive'
              : 'default'
          "
          :disabled="acting"
          @click="submit"
        >
          {{ acting ? 'Memproses…' : 'Konfirmasi' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
