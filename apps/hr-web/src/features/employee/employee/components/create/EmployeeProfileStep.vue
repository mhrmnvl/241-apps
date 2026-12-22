<script setup lang="ts">
import { GENDER_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { vDigits } from '@/shared/directives/vDigits'
</script>

<template>
  <div class="grid items-start gap-4 md:grid-cols-2">
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Lengkap"
      required
      class="md:col-span-2"
    >
      <FormControl>
        <Input
          maxlength="100"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="nik"
      label="NIK (16 digit)"
      required
    >
      <FormControl>
        <Input
          v-digits
          maxlength="16"
          inputmode="numeric"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="gender"
      label="Jenis Kelamin"
      required
    >
      <Select
        :model-value="String(value ?? 'MALE')"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih jenis kelamin" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="MALE">{{ GENDER_LABELS.MALE }}</SelectItem>
          <SelectItem value="FEMALE">{{ GENDER_LABELS.FEMALE }}</SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="birthPlace"
      label="Tempat Lahir"
      required
    >
      <FormControl>
        <Input
          maxlength="100"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="birthDate"
      label="Tanggal Lahir"
      required
      always-float
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          placeholder="Pilih tanggal lahir"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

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
      label="No. HP"
    >
      <FormControl>
        <Input
          maxlength="15"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
