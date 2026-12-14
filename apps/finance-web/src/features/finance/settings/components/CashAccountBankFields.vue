<script setup lang="ts">
import { X } from '@lucide/vue'
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

defineProps<{
  bankOptions: readonly string[]
  otherBankValue: string
  selectedBank: string
  isDefault: boolean
  submitting?: boolean
}>()

const emit = defineEmits<{
  'select-bank': [value: AcceptableValue]
  'update:isDefault': [value: boolean]
}>()
</script>

<template>
  <FloatingField
    v-if="selectedBank === otherBankValue"
    v-slot="{ componentField }"
    name="bankName"
    label="Bank"
  >
    <div class="relative">
      <FormControl>
        <Input
          id="cash-bank-custom-input"
          v-bind="componentField"
          name="bankName"
          class="pr-8"
          :disabled="submitting"
        />
      </FormControl>
      <button
        type="button"
        class="text-muted-foreground hover:text-foreground absolute top-1/2 right-2 -translate-y-1/2"
        aria-label="Kembali ke daftar bank"
        :disabled="submitting"
        @click="emit('select-bank', '')"
      >
        <X class="size-3.5" />
      </button>
    </div>
  </FloatingField>

  <FloatingLabelField
    v-else
    label="Bank"
    for="cash-bank-select"
    :floating="Boolean(selectedBank)"
  >
    <Select
      :model-value="selectedBank"
      :disabled="submitting"
      @update:model-value="(val) => emit('select-bank', val)"
    >
      <SelectTrigger
        id="cash-bank-select"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="bank in bankOptions"
          :key="bank"
          :value="bank"
        >
          {{ bank }}
        </SelectItem>
        <SelectItem :value="otherBankValue">Lainnya</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingField
    v-slot="{ componentField }"
    name="accountNumber"
    label="Nomor Rekening"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="accountNumber"
        :disabled="submitting"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="accountHolder"
    label="Atas Nama"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="accountHolder"
        :disabled="submitting"
      />
    </FormControl>
  </FloatingField>

  <FloatingLabelField
    label="Akun Utama"
    for="cash-default-select"
    floating
  >
    <Select
      :model-value="isDefault ? 'YES' : 'NO'"
      :disabled="submitting"
      @update:model-value="(val) => emit('update:isDefault', val === 'YES')"
    >
      <SelectTrigger
        id="cash-default-select"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="YES">Ya</SelectItem>
        <SelectItem value="NO">Tidak</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
