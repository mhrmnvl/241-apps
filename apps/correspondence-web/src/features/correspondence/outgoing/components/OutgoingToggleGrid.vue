<script setup lang="ts">
import { useId } from 'vue'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import type { LetterLayoutType } from '@/features/correspondence/templates/types'
import type { MetadataToggleField } from '../types'

defineProps<{
  layoutType: LetterLayoutType
  showRecipientBlock: boolean
  showBasmalah: boolean
  showHijriDate: boolean
  showClosingMotto: boolean
  hasAppendix: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  toggle: [field: MetadataToggleField, value: boolean]
}>()

const recipientSwitchId = useId()
const basmalahSwitchId = useId()
const hijriSwitchId = useId()
const mottoSwitchId = useId()
const appendixSwitchId = useId()
</script>

<template>
  <div class="grid gap-3 sm:grid-cols-2">
    <div
      v-if="layoutType === 'FORMAL_LETTER'"
      class="flex items-center justify-between rounded-md border px-3 py-2"
    >
      <Label :for="recipientSwitchId">Tampilkan Kepada Yth.</Label>
      <Switch
        :id="recipientSwitchId"
        :model-value="showRecipientBlock"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'showRecipientBlock', $event)"
      />
    </div>

    <div class="flex items-center justify-between rounded-md border px-3 py-2">
      <Label :for="basmalahSwitchId">Tampilkan Basmalah</Label>
      <Switch
        :id="basmalahSwitchId"
        :model-value="showBasmalah"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'showBasmalah', $event)"
      />
    </div>

    <div class="flex items-center justify-between rounded-md border px-3 py-2">
      <Label :for="hijriSwitchId">Tampilkan Tanggal Hijriah</Label>
      <Switch
        :id="hijriSwitchId"
        :model-value="showHijriDate"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'showHijriDate', $event)"
      />
    </div>

    <div class="flex items-center justify-between rounded-md border px-3 py-2">
      <Label :for="mottoSwitchId">Tampilkan Motto Persis</Label>
      <Switch
        :id="mottoSwitchId"
        :model-value="showClosingMotto"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'showClosingMotto', $event)"
      />
    </div>

    <div
      class="flex items-center justify-between rounded-md border px-3 py-2 sm:col-span-2"
    >
      <Label :for="appendixSwitchId">Sertakan Halaman Lampiran</Label>
      <Switch
        :id="appendixSwitchId"
        :model-value="hasAppendix"
        :disabled="disabled"
        @update:model-value="emit('toggle', 'hasAppendix', $event)"
      />
    </div>
  </div>
</template>
