<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  disabled?: boolean
  previewNumber: string
}>()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ componentField }"
      name="institutionCode"
      label="Kode Lembaga"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="40"
          placeholder="MTs-241"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="academicYearCode"
      label="Kode Tahun Ajaran"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="20"
          placeholder="26.27"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <div class="sm:col-span-2 space-y-1">
      <FloatingField
        v-slot="{ componentField }"
        name="numberPattern"
        label="Pola Nomor Surat"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="120"
            placeholder="{seq}/{inst}/{code}/{romanMonth}/{year}"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
      <p class="text-xs text-muted-foreground">
        Token: {seq}, {inst}, {code}, {ay}, {romanMonth}, {year} · Contoh:
        <span class="font-medium tabular-nums">{{ previewNumber }}</span>
      </p>
    </div>

    <FloatingField
      v-slot="{ componentField }"
      name="defaultCity"
      label="Kota Default Surat"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="80"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="phone"
      label="Telepon Madrasah"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="40"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="email"
      label="Email Madrasah"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          type="email"
          maxlength="150"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="accreditationBar"
      label="Baris Akreditasi / NSM"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="255"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="arabicInstitutionName"
      label="Nama Madrasah (Tulisan Arab)"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          dir="rtl"
          maxlength="200"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="institutionTitle"
      label="Judul Kop Surat"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="200"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <div class="sm:col-span-2">
      <FloatingField
        v-slot="{ componentField }"
        name="addressLines"
        label="Alamat Kop Surat"
        required
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="2"
            maxlength="1000"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="sm:col-span-2">
      <FloatingField
        v-slot="{ componentField }"
        name="closingMottoArabic"
        label="Salam / Motto Penutup Arab"
        required
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            dir="rtl"
            rows="2"
            maxlength="1000"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>
  </div>
</template>
