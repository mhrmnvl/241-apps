<script setup lang="ts">
import { useId } from 'vue'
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
import { Switch } from '@mts241alikhlash/ui/switch'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { LAYOUT_TYPE_LABELS } from '../config/placeholders'

defineProps<{
  isActive: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:isActive': [value: boolean]
}>()

const activeSwitchId = useId()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="code"
    label="Kode Klasifikasi"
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
    name="name"
    label="Nama Kategori"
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
    v-slot="{ value, handleChange }"
    name="defaultLayout"
    label="Tata Letak Default"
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
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="(label, key) in LAYOUT_TYPE_LABELS"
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
    name="sequencePadding"
    label="Jumlah Digit Urutan"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        type="number"
        min="1"
        max="8"
        class="tabular-nums"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="numberPattern"
    label="Override Pola Nomor (Opsional)"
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
    name="sortOrder"
    label="Urutan Tampil"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        type="number"
        min="0"
        max="9999"
        class="tabular-nums"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="description"
    label="Keterangan (Opsional)"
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
      <Label :for="activeSwitchId">Status Aktif</Label>
      <p class="text-control text-muted-foreground">
        Nonaktifkan jika kategori tidak lagi dipakai untuk surat baru.
      </p>
    </div>
    <Switch
      :id="activeSwitchId"
      :model-value="isActive"
      :disabled="disabled"
      @update:model-value="emit('update:isActive', $event)"
    />
  </div>
</template>
