<script setup lang="ts">
import { MARITAL_STATUS_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { ref, onMounted } from 'vue'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { profileReferenceApi } from '../api/profileReferenceApi'

const religions = ref<{ id: string; name: string }[]>([])
const bloodTypes = ref<{ id: string; name: string }[]>([])

onMounted(async () => {
  try {
    const [religionRows, bloodTypeRows] = await Promise.all([
      profileReferenceApi.getReligions(),
      profileReferenceApi.getBloodTypes(),
    ])
    religions.value = religionRows
    bloodTypes.value = bloodTypeRows
  } catch (error) {
    console.error('Gagal memuat data master untuk profil:', error)
  }
})
</script>

<template>
  <div class="grid gap-x-4 gap-y-2 md:grid-cols-2 p-1">
    <FloatingField
      v-slot="{ componentField }"
      name="email"
      label="Email"
    >
      <FormControl>
        <Input
          type="email"
          maxlength="255"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="phone"
      label="No. Handphone"
    >
      <FormControl>
        <Input
          maxlength="15"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>
    <FloatingField
      v-slot="{ value, handleChange }"
      name="bloodTypeId"
      label="Golongan Darah"
    >
      <Select
        :model-value="typeof value === 'string' ? value : undefined"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="none"> Tidak Tahu / Kosong </SelectItem>
          <SelectItem
            v-for="bt in bloodTypes"
            :key="bt.id"
            :value="bt.id"
          >
            {{ bt.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>
    <FloatingField
      v-slot="{ value, handleChange }"
      name="religionId"
      label="Agama"
    >
      <Select
        :model-value="typeof value === 'string' ? value : undefined"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="none"> Tidak Diisi / Kosong </SelectItem>
          <SelectItem
            v-for="rel in religions"
            :key="rel.id"
            :value="rel.id"
          >
            {{ rel.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>
    <FloatingField
      v-slot="{ value, handleChange }"
      name="maritalStatus"
      label="Status Pernikahan"
    >
      <Select
        :model-value="typeof value === 'string' ? value : undefined"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="none"> Tidak Diisi / Kosong </SelectItem>
          <SelectItem
            v-for="(label, status) in MARITAL_STATUS_LABELS"
            :key="status"
            :value="status"
          >
            {{ label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="kk"
      label="No. Kartu Keluarga (KK)"
    >
      <FormControl>
        <Input
          maxlength="16"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="npwp"
      label="NPWP"
    >
      <FormControl>
        <Input
          maxlength="20"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
