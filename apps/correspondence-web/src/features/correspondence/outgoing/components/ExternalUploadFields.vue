<script setup lang="ts">
import { useId } from 'vue'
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
import { Switch } from '@mts241alikhlash/ui/switch'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { LetterCategoryWithSequence } from '@/features/correspondence/templates/types'

defineProps<{
  activeCategories: LetterCategoryWithSequence[]
  letterDate: string
  issueImmediately: boolean
  selectedFileName: string | null
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:categoryId': [value: string]
  'update:letterDate': [value: string]
  'update:issueImmediately': [value: boolean]
  'file-select': [event: Event]
  'file-clear': []
}>()

const issueSwitchId = useId()

function handleCategoryChange(value: AcceptableValue): void {
  if (typeof value === 'string') {
    emit('update:categoryId', value)
  }
}
</script>

<template>
  <FloatingField
    v-slot="{ value }"
    name="categoryId"
    label="Kategori Surat"
    always-float
    required
  >
    <Select
      :model-value="value"
      :disabled="disabled"
      @update:model-value="handleCategoryChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih kategori" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="cat in activeCategories"
          :key="cat.id"
          :value="cat.id"
        >
          {{ cat.code }} — {{ cat.name }}
        </SelectItem>
      </SelectContent>
    </Select>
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

  <FloatingField
    v-slot="{ componentField }"
    name="subject"
    label="Perihal Surat"
    required
    class="sm:col-span-2"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="recipientSummary"
    label="Ringkasan Tujuan (Opsional)"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="city"
    label="Kota"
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
    v-slot="{ componentField }"
    name="notes"
    label="Catatan (Opsional)"
    always-float
    class="sm:col-span-2"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="2"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <div
    class="flex items-center justify-between rounded-md border px-3 py-2 sm:col-span-2"
  >
    <div>
      <Label :for="issueSwitchId">Langsung Terbitkan Nomor</Label>
      <p class="text-control text-muted-foreground">
        Alokasikan nomor resmi secara otomatis saat arsip disimpan.
      </p>
    </div>
    <Switch
      :id="issueSwitchId"
      :model-value="issueImmediately"
      :disabled="disabled"
      @update:model-value="emit('update:issueImmediately', $event)"
    />
  </div>

  <div class="space-y-2 sm:col-span-2">
    <Label>Berkas Scan PDF / Gambar (Opsional)</Label>
    <FileDropzone
      accept=".pdf,.png,.jpg,.jpeg,.webp"
      aria-label="Unggah berkas arsip surat eksternal"
      placeholder="Klik atau tarik PDF/gambar arsip ke sini"
      hint="PDF, PNG, JPG, atau WebP (maks 5 MB)"
      :file-name="selectedFileName"
      clearable
      :disabled="disabled"
      @change="emit('file-select', $event)"
      @clear="emit('file-clear')"
    />
  </div>
</template>
