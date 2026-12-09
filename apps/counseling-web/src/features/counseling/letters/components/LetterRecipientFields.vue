<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  disabled?: boolean
}>()
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
      <FloatingField
        v-slot="{ componentField }"
        name="recipientName"
        label="Kepada / Nama Penerima"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="200"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="recipientAddress"
        label="Alamat Penerima"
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
        name="parentName"
        label="Nama Orang Tua / Wali"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="150"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="birthPlaceDate"
        label="Tempat, Tanggal Lahir Santri"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="120"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <FloatingField
      v-slot="{ componentField }"
      name="bodyText"
      label="Paragraf Pembuka / Isi Surat (Teks Biasa)"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="4"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
