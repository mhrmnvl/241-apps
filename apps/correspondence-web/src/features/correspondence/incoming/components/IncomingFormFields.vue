<script setup lang="ts">
import { DatePicker, FileDropzone } from '@mts241alikhlash/ui'
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { INCOMING_URGENCY_LABELS } from '../schemas/incomingSchemas'
import type { IncomingLetterUrgency } from '../types'

defineProps<{
  letterDate: string
  receivedDate: string
  existingFileName?: string | null
  selectedFileName: string | null
  canUploadFile: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:letterDate': [value: string]
  'update:receivedDate': [value: string]
  'update:urgency': [value: IncomingLetterUrgency]
  'file-select': [event: Event]
  'file-clear': []
}>()

const URGENCY_OPTIONS = Object.entries(INCOMING_URGENCY_LABELS) as [
  IncomingLetterUrgency,
  string,
][]

function handleUrgencyChange(value: AcceptableValue): void {
  if (value === 'NORMAL' || value === 'IMPORTANT' || value === 'URGENT') {
    emit('update:urgency', value)
  }
}
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="originLetterNumber"
    label="Nomor Surat Asal"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        class="tabular-nums"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="senderName"
    label="Pengirim"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingLabelField
    label="Tanggal Surat"
    required
    floating
  >
    <DatePicker
      :model-value="letterDate"
      allow-future-dates
      :disabled="disabled"
      @update:model-value="emit('update:letterDate', $event)"
    />
  </FloatingLabelField>

  <FloatingLabelField
    label="Tanggal Terima"
    required
    floating
  >
    <DatePicker
      :model-value="receivedDate"
      allow-future-dates
      :disabled="disabled"
      @update:model-value="emit('update:receivedDate', $event)"
    />
  </FloatingLabelField>

  <FloatingField
    v-slot="{ componentField }"
    name="subject"
    label="Perihal Surat"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value }"
    name="urgency"
    label="Sifat Surat"
    always-float
    required
  >
    <Select
      :model-value="value"
      :disabled="disabled"
      @update:model-value="handleUrgencyChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="[key, label] in URGENCY_OPTIONS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="summary"
    label="Ringkasan (Opsional)"
    always-float
    class="sm:col-span-2"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="3"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <div
    v-if="canUploadFile"
    class="space-y-2 sm:col-span-2"
  >
    <Label>Berkas Scan PDF / Gambar (Opsional)</Label>
    <p
      v-if="existingFileName && !selectedFileName"
      class="text-control text-muted-foreground"
    >
      Berkas saat ini:
      <span class="font-medium text-foreground">{{ existingFileName }}</span>
    </p>
    <FileDropzone
      accept=".pdf,.png,.jpg,.jpeg,.webp"
      aria-label="Unggah berkas scan surat masuk"
      placeholder="Klik atau tarik PDF/gambar scan ke sini"
      hint="PDF, PNG, JPG, atau WebP (maks 5 MB)"
      :file-name="selectedFileName"
      clearable
      :disabled="disabled"
      @change="emit('file-select', $event)"
      @clear="emit('file-clear')"
    />
  </div>
</template>
