<script setup lang="ts">
import { DatePicker, FileDropzone } from '@mts241alikhlash/ui'
import { FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import type { FormOptionsDto } from '../../shared/types'

defineProps<{
  accounts: FormOptionsDto['bankAccounts']
  today: string
  isSaving: boolean
  fileName?: string
  fileError: string | null
}>()

const emit = defineEmits<{
  pickFile: [event: Event]
  clearFile: []
}>()

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}
</script>

<template>
  <AdmissionField
    v-slot="{ value, handleChange }"
    name="bankAccountId"
    label="Rekening Tujuan"
    required
  >
    <Select
      :model-value="toStr(value)"
      :disabled="isSaving"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="acc in accounts"
          :key="acc.id"
          :value="acc.id"
        >
          {{ acc.bankName }} — {{ acc.accountNumber }} (a.n.
          {{ acc.accountHolder }})
        </SelectItem>
      </SelectContent>
    </Select>
  </AdmissionField>

  <div class="grid gap-x-4 gap-y-1 sm:grid-cols-2">
    <AdmissionField
      v-slot="{ componentField }"
      name="bankName"
      label="Bank Pengirim"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="isSaving"
        />
      </FormControl>
    </AdmissionField>

    <AdmissionField
      v-slot="{ componentField }"
      name="senderAccountName"
      label="Nama Pengirim"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="isSaving"
        />
      </FormControl>
    </AdmissionField>
  </div>

  <AdmissionField
    v-slot="{ value, setValue }"
    name="transferDate"
    label="Tanggal Transfer"
    required
    always-float
  >
    <FormControl>
      <div class="birth-date-picker">
        <DatePicker
          :model-value="toStr(value)"
          :max-date="today"
          placeholder=""
          :disabled="isSaving"
          @update:model-value="setValue"
        />
      </div>
    </FormControl>
  </AdmissionField>

  <div class="space-y-1.5">
    <p class="text-control font-medium">
      Bukti Transfer <span class="text-destructive">*</span>
    </p>
    <FileDropzone
      :file-name="fileName"
      clearable
      :disabled="isSaving"
      :invalid="!!fileError"
      aria-label="Pilih bukti transfer"
      hint="JPG, PNG, atau PDF, maks. 10 MB"
      @change="emit('pickFile', $event)"
      @clear="emit('clearFile')"
    />
    <p
      v-if="fileError"
      class="text-control text-destructive"
    >
      {{ fileError }}
    </p>
  </div>
</template>
