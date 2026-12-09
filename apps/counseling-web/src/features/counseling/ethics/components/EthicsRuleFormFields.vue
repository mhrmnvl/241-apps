<script setup lang="ts">
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { ETHICS_SEVERITY_LABELS } from '@/shared/labels'
import type { EthicsSeverity } from '../types'

defineProps<{
  isActive: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:isActive': [value: boolean]
}>()

const severityOptions: readonly EthicsSeverity[] = [
  'LIGHT',
  'MODERATE',
  'SEVERE',
]
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ componentField }"
      name="code"
      label="Kode Aturan"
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
      name="article"
      label="Pasal"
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
      name="title"
      label="Judul Aturan"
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
      v-slot="{ value, handleChange }"
      name="severity"
      label="Tingkat Pelanggaran"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tingkat" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in severityOptions"
            :key="opt"
            :value="opt"
          >
            {{ ETHICS_SEVERITY_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="points"
      label="Poin Pelanggaran"
      always-float
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="poin"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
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
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="defaultSanction"
      label="Sanksi Bawaan"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="description"
    label="Deskripsi Aturan"
    required
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="3"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <div class="flex items-center gap-2">
    <Checkbox
      id="ethics-rule-active"
      :model-value="isActive"
      :disabled="disabled"
      @update:model-value="emit('update:isActive', Boolean($event))"
    />
    <Label for="ethics-rule-active">Aturan aktif digunakan</Label>
  </div>
</template>
