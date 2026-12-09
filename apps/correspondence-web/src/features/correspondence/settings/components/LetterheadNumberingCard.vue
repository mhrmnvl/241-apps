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
      <CardTitle size="md">Penomoran &amp; Penutup Surat</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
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
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>

        <FloatingField
          v-slot="{ componentField }"
          name="defaultCity"
          label="Kota Default Surat"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
      </div>

      <div class="space-y-1">
        <FloatingField
          v-slot="{ componentField }"
          name="defaultNumberPattern"
          label="Pola Nomor Surat Default"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              class="tabular-nums"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
        <p class="text-control text-muted-foreground">
          Token yang tersedia: {seq}, {inst}, {code}, {romanMonth}, {month},
          {year}.
        </p>
      </div>

      <FloatingField
        v-slot="{ componentField }"
        name="closingMottoArabic"
        label="Motto Penutup (Teks Arab)"
        required
        always-float
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            dir="rtl"
            rows="3"
            class="font-arabic"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </CardContent>
  </Card>
</template>
