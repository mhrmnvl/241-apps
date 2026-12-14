<script setup lang="ts">
import { computed, reactive, useId } from 'vue'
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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { examBankService } from '@/features/exam-bank/services/examBankService'
import type { TemplateCounts } from '@/features/exam-bank/types'

defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const fieldId = useId()
const form = reactive({
  pg: '20',
  pgKompleks: '10',
  benarSalah: '10',
  isian: '0',
  uraian: '5',
})

const FIELDS: { key: keyof TemplateCounts; label: string }[] = [
  { key: 'pg', label: 'PG' },
  { key: 'pgKompleks', label: 'PG Kompleks' },
  { key: 'benarSalah', label: 'Benar/Salah' },
  { key: 'isian', label: 'Isian' },
  { key: 'uraian', label: 'Uraian' },
]

const isCount = (value: string) => /^\d+$/.test(value) && Number(value) <= 100
const valid = computed(() => FIELDS.every(({ key }) => isCount(form[key])))

function download() {
  const counts: TemplateCounts = {
    pg: Number(form.pg),
    pgKompleks: Number(form.pgKompleks),
    benarSalah: Number(form.benarSalah),
    isian: Number(form.isian),
    uraian: Number(form.uraian),
  }
  void examBankService.downloadTemplate('docx', { layout: 'vertical', counts })
  emit('update:open', false)
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Template Word (vertikal)</DialogTitle>
        <DialogDescription>
          Isi jumlah soal per bagian. Jumlah standar sudah terisi, angka 0
          sampai 100.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-3">
        <FloatingLabelField
          v-for="field in FIELDS"
          :key="field.key"
          :label="`Jumlah soal ${field.label}`"
          :for="`${fieldId}-${field.key}`"
          floating
        >
          <Input
            :id="`${fieldId}-${field.key}`"
            v-model="form[field.key]"
            type="number"
            inputmode="numeric"
            min="0"
            max="100"
          />
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="!valid"
          @click="download"
        >
          Unduh
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
