<script setup lang="ts">
import { AppCombobox } from '@mts241alikhlash/ui'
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
import type { Classroom } from '@/features/lookup/classroom'

defineProps<{
  fixedPackageId?: string
  packageName: string
  packageOptions: { value: string; label: string }[]
  selectedPackageId: string
  classrooms: Classroom[]
  classroomsLoaded: boolean
}>()
</script>

<template>
  <FloatingLabelField
    v-if="fixedPackageId"
    label="Paket"
    for="schedule-package-fixed"
    floating
  >
    <Input
      id="schedule-package-fixed"
      :model-value="packageName"
      disabled
    />
  </FloatingLabelField>
  <FloatingField
    v-else
    v-slot="{ value, handleChange }"
    name="packageId"
    label="Paket"
    required
    always-float
  >
    <div class="content-start">
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="packageOptions"
          placeholder="Pilih paket"
          @update:model-value="handleChange"
        />
      </FormControl>
    </div>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="classroomId"
    label="Kelas"
    required
  >
    <div class="content-start">
      <Select
        :model-value="
          typeof value === 'string' && value !== '' ? value : undefined
        "
        :disabled="!selectedPackageId"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih kelas" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="classroom in classrooms"
            :key="classroom.id"
            :value="classroom.id"
          >
            {{ classroom.name ?? classroom.displayName }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </FloatingField>
  <p
    v-if="classroomsLoaded && classrooms.length === 0"
    class="text-control text-muted-foreground sm:col-span-2"
  >
    Tidak ada kelas aktif untuk tingkat ini. Pastikan semester aktif sudah
    diatur.
  </p>
</template>
