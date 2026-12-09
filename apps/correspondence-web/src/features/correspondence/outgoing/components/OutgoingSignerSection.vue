<script setup lang="ts">
import { useId } from 'vue'
import { Save, Send } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { CorrespondenceSigner } from '@/features/correspondence/settings/types'

defineProps<{
  signerId: string | null
  useDigitalSignature: boolean
  useDigitalStamp: boolean
  notes: string
  activeSigners: CorrespondenceSigner[]
  isNewMode: boolean
  isEditable: boolean
  isSaving: boolean
  canCreate: boolean
  canSignDigital: boolean
}>()

const emit = defineEmits<{
  'signer-change': [value: string]
  'update:useDigitalSignature': [value: boolean]
  'update:useDigitalStamp': [value: boolean]
  'update:notes': [value: string]
  save: [issueAfterSave: boolean]
}>()

const digitalSignatureId = useId()
const digitalStampId = useId()

function onSignerChange(value: AcceptableValue): void {
  if (typeof value === 'string') emit('signer-change', value)
}
</script>

<template>
  <div class="space-y-3 rounded-md border p-3">
    <FloatingLabelField
      label="Pejabat Penandatangan"
      floating
    >
      <Select
        :model-value="signerId ?? 'NONE'"
        :disabled="!isEditable || isSaving"
        data-testid="outgoing-signer-select"
        @update:model-value="onSignerChange"
      >
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih penandatangan" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="NONE">Belum dipilih</SelectItem>
          <SelectItem
            v-for="item in activeSigners"
            :key="item.id"
            :value="item.id"
          >
            {{ item.name }} — {{ item.title }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <div
      v-if="canSignDigital"
      class="grid gap-2 sm:grid-cols-2"
    >
      <label
        :for="digitalSignatureId"
        class="flex cursor-pointer items-center gap-2 rounded-md border px-3 py-2"
      >
        <Checkbox
          :id="digitalSignatureId"
          :model-value="useDigitalSignature"
          :disabled="!isEditable || isSaving"
          data-testid="toggle-digital-signature"
          @update:model-value="
            emit('update:useDigitalSignature', $event === true)
          "
        />
        <span class="text-control">Tampilkan TTD Digital</span>
      </label>

      <label
        :for="digitalStampId"
        class="flex cursor-pointer items-center gap-2 rounded-md border px-3 py-2"
      >
        <Checkbox
          :id="digitalStampId"
          :model-value="useDigitalStamp"
          :disabled="!isEditable || isSaving"
          data-testid="toggle-digital-stamp"
          @update:model-value="emit('update:useDigitalStamp', $event === true)"
        />
        <span class="text-control">Tampilkan Stempel Digital</span>
      </label>
    </div>

    <FloatingLabelField
      label="Catatan Internal (Opsional)"
      floating
    >
      <Textarea
        :model-value="notes"
        rows="2"
        :disabled="!isEditable || isSaving"
        @update:model-value="emit('update:notes', String($event))"
      />
    </FloatingLabelField>
  </div>

  <div
    v-if="isEditable"
    class="flex flex-wrap items-center justify-end gap-2"
  >
    <Button
      type="button"
      variant="outline"
      :disabled="isSaving"
      data-testid="save-draft-button"
      @click="emit('save', false)"
    >
      <Save aria-hidden="true" />
      {{ isSaving ? 'Menyimpan...' : 'Simpan Draf' }}
    </Button>
    <Button
      v-if="canCreate"
      type="button"
      :disabled="isSaving"
      data-testid="save-and-issue-button"
      @click="emit('save', true)"
    >
      <Send aria-hidden="true" />
      {{ isNewMode ? 'Simpan & Terbitkan' : 'Simpan & Terbitkan Nomor' }}
    </Button>
  </div>
</template>
