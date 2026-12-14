<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import { AppCombobox, type ComboboxOption } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { PARENT_RELATION_OPTIONS } from '@/features/academic/parent'

defineProps<{
  isEditing: boolean
  formError: string | null
  isSaving: boolean
  canReadStudents: boolean
  canReadParents: boolean
  studentOptions: ComboboxOption[]
  parentOptions: ComboboxOption[]
  fallbackStudentName: string
  fallbackParentName: string
}>()

const emit = defineEmits<{ setIsPrimary: [value: boolean] }>()
</script>

<template>
  <Alert
    v-if="formError"
    variant="destructive"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>{{ formError }}</AlertDescription>
  </Alert>

  <Alert
    v-if="!isEditing && (!canReadStudents || !canReadParents)"
    role="status"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>
      Daftar siswa atau orang tua tidak dapat dimuat karena izin baca belum
      tersedia.
    </AlertDescription>
  </Alert>

  <FloatingField
    v-if="canReadStudents && !isEditing"
    v-slot="{ value, handleChange }"
    name="studentId"
    label="Siswa"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="studentOptions"
        placeholder="Pilih Siswa..."
        search-placeholder="Cari nama siswa..."
        empty-text="Siswa tidak ditemukan."
        :disabled="isSaving"
        @update:model-value="(val) => handleChange(val ?? '')"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-else
    name="studentId"
    label="Siswa"
    always-float
  >
    <FormControl>
      <Input
        :model-value="fallbackStudentName"
        disabled
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-if="canReadParents && !isEditing"
    v-slot="{ value, handleChange }"
    name="parentId"
    label="Orang Tua / Wali"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="parentOptions"
        placeholder="Pilih Orang Tua/Wali..."
        search-placeholder="Cari nama orang tua..."
        empty-text="Orang tua/wali tidak ditemukan."
        :disabled="isSaving"
        @update:model-value="(val) => handleChange(val ?? '')"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-else
    name="parentId"
    label="Orang Tua / Wali"
    always-float
  >
    <FormControl>
      <Input
        :model-value="fallbackParentName"
        disabled
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="relation"
    label="Hubungan"
    required
    always-float
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="isSaving"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih Hubungan" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="opt in PARENT_RELATION_OPTIONS"
          :key="opt.value"
          :value="opt.value"
        >
          {{ opt.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value }"
    name="isPrimary"
    label="Wali Utama"
    always-float
  >
    <Select
      :model-value="value ? 'true' : 'false'"
      :disabled="isSaving"
      @update:model-value="(val) => emit('setIsPrimary', val === 'true')"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih Status Wali Utama" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="true">Ya</SelectItem>
        <SelectItem value="false">Tidak</SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>
</template>
