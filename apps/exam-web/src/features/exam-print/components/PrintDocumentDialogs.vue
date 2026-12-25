<script setup lang="ts">
import { computed, useId } from 'vue'
import { Printer } from '@lucide/vue'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import type { PrintScopeOption } from '../composables/usePrintScope'
import type { PrintDocumentKey } from '../types'
import { COVERAGES, type Coverage } from './printDocumentColumns'

const props = defineProps<{
  doc: PrintDocumentKey
  title: string
  canManageEvents: boolean
  printOpen: boolean
  confirmingReset: boolean
  resetting: boolean
  coverage: Coverage
  target: string
  scopes: PrintScopeOption[]
}>()

const emit = defineEmits<{
  'update:printOpen': [value: boolean]
  'update:confirmingReset': [value: boolean]
  'update:coverage': [value: Coverage]
  'update:target': [value: string]
  confirmPrint: []
  confirmReset: []
}>()

const scopeFieldId = useId()
const targetFieldId = useId()

const availableCoverages = computed(() =>
  (Object.keys(COVERAGES) as Coverage[]).filter(
    (key) => key === 'all' || props.scopes.some((item) => item.group === key),
  ),
)

const targetScopes = computed(() =>
  props.scopes.filter((item) => item.group === props.coverage),
)

const targetLabel = computed(() =>
  props.coverage === 'grade'
    ? 'Tingkat'
    : props.coverage === 'room'
      ? 'Ruang'
      : 'Kelas',
)

const targetPlaceholder = computed(() =>
  props.coverage === 'grade'
    ? 'Pilih tingkat'
    : props.coverage === 'room'
      ? 'Pilih ruangan'
      : 'Pilih kelas',
)

const canConfirm = computed(
  () =>
    props.coverage === 'all' ||
    targetScopes.value.some((item) => item.key === props.target),
)

function changeCoverage(value: AcceptableValue) {
  const next = typeof value === 'string' ? value : ''
  if (
    next !== 'all' &&
    next !== 'room' &&
    next !== 'class' &&
    next !== 'grade'
  ) {
    return
  }
  emit('update:coverage', next)
  emit('update:target', '')
}
</script>

<template>
  <Dialog
    :open="printOpen"
    @update:open="emit('update:printOpen', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Cetak {{ title }}</DialogTitle>
        <DialogDescription>
          Pilih bagian dokumen yang dicetak.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <FloatingLabelField
          label="Cakupan"
          :for="scopeFieldId"
          floating
        >
          <Select
            :model-value="coverage"
            @update:model-value="changeCoverage"
          >
            <SelectTrigger
              :id="scopeFieldId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="key in availableCoverages"
                :key="key"
                :value="key"
              >
                {{ COVERAGES[key] }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>

        <FloatingLabelField
          v-if="coverage !== 'all'"
          :label="targetLabel"
          :for="targetFieldId"
          floating
        >
          <Select
            :model-value="target"
            @update:model-value="emit('update:target', String($event ?? ''))"
          >
            <SelectTrigger
              :id="targetFieldId"
              class="w-full"
            >
              <SelectValue :placeholder="targetPlaceholder" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="item in targetScopes"
                :key="item.key"
                :value="item.key"
              >
                {{ item.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          variant="outline"
          @click="emit('update:printOpen', false)"
        >
          Batal
        </Button>
        <Button
          :disabled="!canConfirm"
          @click="emit('confirmPrint')"
        >
          <Printer class="size-4" />
          Cetak
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <Dialog
    v-if="doc === 'cards' && canManageEvents"
    :open="confirmingReset"
    @update:open="emit('update:confirmingReset', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Atur ulang kata sandi siswa?</DialogTitle>
        <DialogDescription>
          Kata sandi lama semua siswa pada tampilan ini tidak berlaku lagi.
          Kartu yang sudah tercetak sebelumnya ikut tidak berlaku. Kata sandi
          baru hanya tampil di halaman ini dan hilang bila halaman dimuat ulang,
          jadi cetak sebelum meninggalkannya.
        </DialogDescription>
      </DialogHeader>
      <DialogFooter standard>
        <Button
          variant="outline"
          @click="emit('update:confirmingReset', false)"
        >
          Batal
        </Button>
        <Button
          :disabled="resetting"
          @click="emit('confirmReset')"
        >
          Atur ulang kata sandi
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
