<script setup lang="ts">
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { RESTRICTION_LABELS } from '../../shared/config'

defineProps<{
  isSystem: boolean
  submitting?: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="code"
    label="Kode Pos"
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
    label="Nama Pos"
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
    name="restriction"
    label="Sifat Pembatasan (ISAK 35)"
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
    name="sortOrder"
    label="Urutan Tampil"
    always-float
  >
    <FormControl>
      <FormattedNumberInput
        :model-value="value"
        numeric
        :max-digits="4"
        :disabled="submitting"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="description"
    label="Deskripsi"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="3"
        :disabled="submitting"
      />
    </FormControl>
  </FloatingField>
</template>
