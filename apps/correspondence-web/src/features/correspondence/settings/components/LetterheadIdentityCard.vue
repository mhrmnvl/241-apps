<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'

defineProps<{
  disabled: boolean
  contact: string
}>()
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">Identitas Kop Surat</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <FloatingField
        v-slot="{ componentField }"
        name="institutionTitle"
        label="Nama Utama Lembaga"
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
        name="arabicInstitutionName"
        label="Nama Lembaga (Teks Arab)"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            dir="rtl"
            class="font-arabic"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <p class="text-sm text-muted-foreground">
        Alamat, telepon, dan email diambil dari menu Profil Sekolah di aplikasi
        Admin:
        <span class="text-foreground">{{ contact }}</span>
      </p>

      <FloatingField
        v-slot="{ componentField }"
        name="accreditationBar"
        label="Baris NSM &amp; Akreditasi"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </CardContent>
  </Card>
</template>
