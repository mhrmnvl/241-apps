<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { DatePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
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
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  CASHIER_DEPOSIT_SOURCE_SHORT_LABELS,
  CASHIER_DEPOSIT_SOURCE_VARIANTS,
} from '../../shared/config'
import type { CashierDepositItem } from '../../shared/types'
import type { EditDepositCandidate } from '../composables/useDepositWorkflow'

defineProps<{
  target: CashierDepositItem | null
  candidates: EditDepositCandidate[]
  selectedKeys: Record<string, boolean>
  errorMessage: string | null
  submitting: boolean
}>()

const emit = defineEmits<{
  close: []
  save: []
  toggleCandidate: [key: string, checked: boolean]
}>()

const editDate = defineModel<string>('editDate', { required: true })
const editNote = defineModel<string>('editNote', { required: true })

function onToggle(key: string, event: Event) {
  emit('toggleCandidate', key, (event.target as HTMLInputElement).checked)
}
</script>

<template>
  <Dialog
    :open="target !== null"
    :busy="submitting"
    @update:open="(val) => val || emit('close')"
  >
    <DialogContent
      size="xl"
      data-testid="edit-deposit-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          Revisi Konsep Setoran{{ target ? ` (${target.depositNumber})` : '' }}
        </DialogTitle>
        <DialogDescription>
          Sesuaikan tanggal, catatan, atau daftar penerimaan tunai yang ikut
          disetor, lalu simpan kembali sebagai draf.
        </DialogDescription>
      </DialogHeader>

      <DialogBody
        v-if="target"
        class="space-y-4"
      >
        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <div class="grid gap-4 sm:grid-cols-2">
          <div class="space-y-1.5">
            <Label for="edit-deposit-date">Tanggal Setor</Label>
            <DatePicker
              id="edit-deposit-date"
              v-model="editDate"
              :disabled="submitting"
            />
          </div>
          <div class="space-y-1.5">
            <Label for="edit-deposit-note">Catatan</Label>
            <Input
              id="edit-deposit-note"
              v-model="editNote"
              :disabled="submitting"
            />
          </div>
        </div>

        <div class="space-y-2">
          <Label>Dokumen dalam Setoran &amp; Penerimaan Belum Disetor</Label>
          <div class="max-h-56 space-y-1.5 overflow-auto rounded-md border p-2">
            <label
              v-for="item in candidates"
              :key="item.key"
              class="flex cursor-pointer items-center justify-between gap-2 rounded border bg-card px-3 py-1.5 text-control"
            >
              <span class="flex flex-wrap items-center gap-2">
                <input
                  type="checkbox"
                  class="size-4 accent-primary"
                  :checked="Boolean(selectedKeys[item.key])"
                  :disabled="submitting || item.isVoided"
                  @change="onToggle(item.key, $event)"
                />
                <Badge
                  :variant="CASHIER_DEPOSIT_SOURCE_VARIANTS[item.sourceType]"
                >
                  {{ CASHIER_DEPOSIT_SOURCE_SHORT_LABELS[item.sourceType] }}
                </Badge>
                <span class="font-medium tabular-nums">
                  {{ item.documentNumber }}
                </span>
                <span class="text-muted-foreground">
                  {{ item.label }}
                </span>
                <Badge
                  v-if="item.isVoided"
                  variant="destructive"
                >
                  Dibatalkan
                </Badge>
              </span>
              <span class="font-medium tabular-nums">
                {{ formatRupiah(item.amount) }}
              </span>
            </label>
          </div>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="submitting"
          @click="emit('close')"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="submitting"
          @click="emit('save')"
        >
          {{ submitting ? 'Menyimpan...' : 'Simpan Draf' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
