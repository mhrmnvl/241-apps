<script setup lang="ts">
import { useId } from 'vue'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'

defineProps<{
  isDefault: boolean
  isActive: boolean
  linked: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:isDefault': [value: boolean]
  'update:isActive': [value: boolean]
}>()

const defaultSwitchId = useId()
const activeSwitchId = useId()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="name"
    label="Nama Lengkap &amp; Gelar"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled || linked"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="title"
    label="Jabatan Tampil"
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
    name="nip"
    label="NIP / NIY (Opsional)"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        class="tabular-nums"
        :disabled="disabled || linked"
      />
    </FormControl>
  </FloatingField>

  <div class="flex items-center justify-between rounded-md border px-3 py-2">
    <div>
      <Label :for="defaultSwitchId">Penandatangan Default</Label>
      <p class="text-control text-muted-foreground">
        Dipilih otomatis saat membuat surat keluar baru.
      </p>
    </div>
    <Switch
      :id="defaultSwitchId"
      :model-value="isDefault"
      :disabled="disabled"
      @update:model-value="emit('update:isDefault', $event)"
    />
  </div>

  <div class="flex items-center justify-between rounded-md border px-3 py-2">
    <div>
      <Label :for="activeSwitchId">Status Aktif</Label>
      <p class="text-control text-muted-foreground">
        Nonaktifkan jika pejabat sudah tidak menandatangani surat baru.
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
