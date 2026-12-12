<script setup lang="ts">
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
import type { Position } from '../../../position/types'
import type { EmploymentTypeOption, PositionCategoryRef } from '../../types'
import { positionCategoryLabel } from '../../utils'

defineProps<{
  employmentTypes: EmploymentTypeOption[]
  categoryOptions: PositionCategoryRef[]
  filteredPositions: Position[]
  kategori: string
}>()

const emit = defineEmits<{
  'update:kategori': [value: string]
  clearPrimaryPosition: []
}>()
</script>

<template>
  <div class="grid items-start gap-4 md:grid-cols-2">
    <FloatingField
      v-slot="{ componentField }"
      name="nip"
      label="NIP"
    >
      <FormControl>
        <Input
          maxlength="20"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="nuptk"
      label="NUPTK"
    >
      <FormControl>
        <Input
          maxlength="20"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="employmentTypeId"
      label="Status Kepegawaian"
      required
    >
      <Select
        :model-value="String(value ?? '')"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih status saat ini" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="et in employmentTypes"
            :key="et.id"
            :value="et.id"
          >
            {{ et.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingLabelField
      label="Kategori (filter)"
      floating
      for="employee-create-category-filter"
    >
      <Select
        :model-value="kategori"
        @update:model-value="
          (v) => {
            emit('update:kategori', typeof v === 'string' ? v : '')
            emit('clearPrimaryPosition')
          }
        "
      >
        <SelectTrigger
          id="employee-create-category-filter"
          class="w-full"
        >
          <SelectValue placeholder="Semua kategori" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="cat in categoryOptions"
            :key="cat.id"
            :value="cat.id"
          >
            {{ positionCategoryLabel(cat.code, cat.name) }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="positionId"
      label="Jabatan Utama"
    >
      <div class="md:col-span-2">
        <Select
          :model-value="String(value ?? '')"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih jabatan..." />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="pos in filteredPositions"
              :key="pos.id"
              :value="pos.id"
            >
              {{ pos.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>
  </div>
</template>
