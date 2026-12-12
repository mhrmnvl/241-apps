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
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { computed, ref, useId, watch } from 'vue'
import type { DecisionActionKind, DecisionRowDto } from '../types'

const props = defineProps<{
  kind: DecisionActionKind | null
  row: DecisionRowDto | null
  selectedCount: number
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: [text: string]
}>()

const dialogId = useId()
const note = ref('')
const noteError = ref('')

const TITLES: Record<DecisionActionKind, string> = {
  accept: 'Terima pendaftar',
  reject: 'Tolak pendaftar',
  'accept-many': 'Terima pendaftar terpilih',
  'cancel-acceptance': 'Batalkan penerimaan',
  'cancel-rejection': 'Batalkan penolakan',
}

const reasonRequired = computed(
  () =>
    props.kind === 'reject' ||
    props.kind === 'cancel-acceptance' ||
    props.kind === 'cancel-rejection',
)

const isDestructive = computed(
  () => props.kind === 'reject' || props.kind === 'cancel-acceptance',
)

const description = computed(() => {
  if (props.kind === 'accept-many') {
    return `${props.selectedCount} pendaftar terpilih akan diterima.`
  }
  if (!props.row) return ''
  return `${props.row.applicantName} · ${props.row.registrationNumber}`
})

watch(
  () => [props.kind, props.row],
  () => {
    note.value = ''
    noteError.value = ''
  },
)

function submit(): void {
  const trimmed = note.value.trim()
  if (reasonRequired.value && !trimmed) {
    noteError.value = 'Alasan wajib diisi'
    return
  }
  emit('confirm', trimmed)
}
</script>

<template>
  <Dialog
    :open="Boolean(kind)"
    @update:open="(open) => !open && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>{{ kind ? TITLES[kind] : '' }}</DialogTitle>
        <DialogDescription>{{ description }}</DialogDescription>
      </DialogHeader>
      <form
        data-test="decision-form"
        class="flex flex-1 flex-col justify-between"
        @submit.prevent="submit"
      >
        <div class="dialog-body min-h-0 flex-1 space-y-4 overflow-y-auto">
          <FloatingLabelField
            :label="reasonRequired ? 'Alasan' : 'Catatan (opsional)'"
            :for="`${dialogId}-note`"
            :error="noteError"
            :required="reasonRequired"
            floating
          >
            <Textarea
              :id="`${dialogId}-note`"
              v-model="note"
              rows="3"
              maxlength="1000"
              placeholder=" "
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
