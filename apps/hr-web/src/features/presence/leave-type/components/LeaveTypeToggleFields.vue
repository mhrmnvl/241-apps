<script setup lang="ts">
import {
  FloatingField,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Switch } from '@mts241alikhlash/ui/switch'

defineProps<{
  isEdit: boolean
  isSaving: boolean
  consumesQuota: boolean
}>()

const emit = defineEmits<{
  toggleQuota: [next: boolean]
}>()
</script>

<template>
  <FormField
    v-slot="{ value }"
    name="consumesQuota"
  >
    <FormItem
      class="flex cursor-pointer items-center justify-between rounded-lg border p-3"
      @click="emit('toggleQuota', !value)"
    >
      <FormLabel class="cursor-pointer font-medium">
        Memakai Kuota Tahunan
      </FormLabel>
      <FormControl>
        <Switch
          :model-value="Boolean(value)"
          @update:model-value="emit('toggleQuota', $event)"
        />
      </FormControl>
    </FormItem>
  </FormField>

  <FloatingField
    v-if="consumesQuota"
    v-slot="{ componentField }"
    name="annualQuota"
    label="Kuota Tahunan (hari)"
    required
  >
    <FormControl>
      <Input
        type="number"
        min="1"
        max="365"
        v-bind="componentField"
        :disabled="isSaving"
      />
    </FormControl>
  </FloatingField>

  <FormField
    v-slot="{ value, handleChange }"
    name="requiresDocument"
  >
    <FormItem
      class="flex cursor-pointer items-center justify-between rounded-lg border p-3"
      @click="handleChange(!value)"
    >
      <FormLabel class="cursor-pointer font-medium">
        Wajib Surat Pendukung
      </FormLabel>
      <FormControl>
        <Switch
          :model-value="Boolean(value)"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FormItem>
  </FormField>

  <FormField
    v-if="isEdit"
    v-slot="{ value, handleChange }"
    name="isActive"
  >
    <FormItem
      class="flex cursor-pointer items-center justify-between rounded-lg border p-3"
      @click="handleChange(!value)"
    >
      <FormLabel class="cursor-pointer font-medium">Aktif</FormLabel>
      <FormControl>
        <Switch
          :model-value="Boolean(value)"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FormItem>
  </FormField>
</template>
