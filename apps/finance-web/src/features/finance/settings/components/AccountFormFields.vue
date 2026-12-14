<script setup lang="ts">
import { AppCombobox, type ComboboxOption } from '@mts241alikhlash/ui'
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  ACCOUNT_TYPE_LABELS,
  NORMAL_BALANCE_LABELS,
  RESTRICTION_LABELS,
} from '../../shared/config'

defineProps<{
  isSystem: boolean
  submitting?: boolean
  headerParentOptions: ComboboxOption[]
  isPosting: boolean
}>()

const emit = defineEmits<{
  'update:isPosting': [value: boolean]
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="code"
    label="Kode Akun"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="code"
        :disabled="isSystem || submitting"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="name"
    label="Nama Akun"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="name"
        :disabled="submitting"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="type"
    label="Tipe Akun"
    required
  >
    <Select
      :model-value="value"
      :disabled="isSystem || submitting"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="(label, key) in ACCOUNT_TYPE_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="normalBalance"
    label="Saldo Normal"
    required
  >
    <Select
      :model-value="value"
      :disabled="isSystem || submitting"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="DEBIT">
          {{ NORMAL_BALANCE_LABELS.DEBIT }}
        </SelectItem>
        <SelectItem value="CREDIT">
          {{ NORMAL_BALANCE_LABELS.CREDIT }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="restriction"
    label="Pembatasan ISAK 35"
  >
    <Select
      :model-value="value"
      :disabled="isSystem || submitting"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="NONE">Umum</SelectItem>
        <SelectItem value="UNRESTRICTED">
          {{ RESTRICTION_LABELS.UNRESTRICTED }}
        </SelectItem>
        <SelectItem value="RESTRICTED">
          {{ RESTRICTION_LABELS.RESTRICTED }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="parentId"
    label="Akun Induk"
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="headerParentOptions"
        :disabled="isSystem || submitting"
        placeholder="Tanpa induk"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingLabelField
    label="Jenis"
    for="account-posting-select"
    floating
  >
    <Select
      :model-value="isPosting ? 'POSTING' : 'HEADER'"
      :disabled="isSystem || submitting"
      @update:model-value="(val) => emit('update:isPosting', val === 'POSTING')"
    >
      <SelectTrigger
        id="account-posting-select"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="POSTING">Posting</SelectItem>
        <SelectItem value="HEADER">Header</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
