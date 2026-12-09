<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  disabled: boolean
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

      <FloatingField
        v-slot="{ componentField }"
        name="addressLines"
        label="Alamat Kop Surat"
        required
        always-float
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="3"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <div class="grid gap-4 sm:grid-cols-2">
        <FloatingField
          v-slot="{ componentField }"
          name="phone"
          label="Telepon"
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
          name="email"
          label="Email"
        >
          <FormControl>
            <Input
              v-bind="componentField"
              type="email"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
      </div>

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
