<script setup lang="ts">
import { useId } from 'vue'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import type { LetterLayoutType } from '../types'

export type TemplateToggleField =
  | 'showRecipientBlock'
  | 'showBasmalah'
  | 'showHijriDate'
  | 'showClosingMotto'
  | 'hasAppendix'
  | 'isActive'

export interface TemplateToggleValues {
  layoutType: LetterLayoutType
  showRecipientBlock: boolean
  showBasmalah: boolean
  showHijriDate: boolean
  showClosingMotto: boolean
  hasAppendix: boolean
  isActive: boolean
}

defineProps<{
  values: TemplateToggleValues
  disabled?: boolean
}>()

const emit = defineEmits<{
  toggle: [field: TemplateToggleField, value: boolean]
}>()

const recipientSwitchId = useId()
const basmalahSwitchId = useId()
const hijriSwitchId = useId()
const mottoSwitchId = useId()
const appendixSwitchId = useId()
const activeSwitchId = useId()
</script>

<template>
  <div class="grid gap-3 sm:grid-cols-2">
    <div
      v-if="values.layoutType === 'FORMAL_LETTER'"
      class="flex items-center justify-between rounded-md border px-3 py-2"
    >
      <Label :for="recipientSwitchId">Tampilkan Blok Kepada Yth.</Label>
      <Switch
        :id="recipientSwitchId"
        :model-value="values.showRecipientBlock"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'showRecipientBlock', $event)"
      />
    </div>

    <div class="flex items-center justify-between rounded-md border px-3 py-2">
      <Label :for="basmalahSwitchId">Tampilkan Basmalah</Label>
      <Switch
        :id="basmalahSwitchId"
        :model-value="values.showBasmalah"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'showBasmalah', $event)"
      />
    </div>

    <div class="flex items-center justify-between rounded-md border px-3 py-2">
      <Label :for="hijriSwitchId">Tampilkan Tanggal Hijriah</Label>
      <Switch
        :id="hijriSwitchId"
        :model-value="values.showHijriDate"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'showHijriDate', $event)"
      />
    </div>

    <div class="flex items-center justify-between rounded-md border px-3 py-2">
      <Label :for="mottoSwitchId">Tampilkan Motto Penutup Persis</Label>
      <Switch
        :id="mottoSwitchId"
        :model-value="values.showClosingMotto"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'showClosingMotto', $event)"
      />
    </div>

    <div class="flex items-center justify-between rounded-md border px-3 py-2">
      <Label :for="appendixSwitchId">Sertakan Halaman Lampiran</Label>
      <Switch
        :id="appendixSwitchId"
        :model-value="values.hasAppendix"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'hasAppendix', $event)"
      />
    </div>

    <div class="flex items-center justify-between rounded-md border px-3 py-2">
      <Label :for="activeSwitchId">Status Aktif</Label>
      <Switch
        :id="activeSwitchId"
        :model-value="values.isActive"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'isActive', $event)"
      />
    </div>
  </div>
</template>
