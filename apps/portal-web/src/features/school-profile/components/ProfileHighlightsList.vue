<script setup lang="ts">
import { ArrowDown, ArrowUp, Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import type { SchoolProfileHighlight } from '../types'

defineProps<{
  highlights: readonly SchoolProfileHighlight[]
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="text-control font-medium">
          Program Unggulan ({{ highlights.length }} dari maks. 8)
        </p>
        <p class="text-xs text-muted-foreground">
          Program pertama disorot di halaman publik.
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        :disabled="disabled || highlights.length >= 8"
        @click="helpers.addHighlight"
      >
        <Plus
          class="size-4"
          aria-hidden="true"
        />
        Tambah program unggulan
      </Button>
    </div>

    <p
      v-if="highlights.length === 0"
      class="rounded-md border border-dashed p-4 text-center text-xs text-muted-foreground"
    >
      Belum ada program unggulan. Bagian ini disembunyikan di halaman publik
      sampai Anda menambahkan program.
    </p>

    <Card
      v-for="(item, index) in highlights"
      :key="index"
      gap="none"
    >
      <CardHeader standard>
        <CardTitle size="md">
          Program {{ index + 1 }}: {{ item.title || 'Belum diisi' }}
        </CardTitle>
        <div class="flex shrink-0 items-center gap-1">
          <Button
            type="button"
            variant="outline"
            size="icon"
            :aria-label="`Naikkan program ${index + 1}`"
            :disabled="disabled || index === 0"
            @click="helpers.moveHighlight(index, index - 1)"
          >
            <ArrowUp
              class="size-4"
              aria-hidden="true"
            />
          </Button>
          <Button
            type="button"
            variant="outline"
            size="icon"
            :aria-label="`Turunkan program ${index + 1}`"
            :disabled="disabled || index === highlights.length - 1"
            @click="helpers.moveHighlight(index, index + 1)"
          >
            <ArrowDown
              class="size-4"
              aria-hidden="true"
            />
          </Button>
          <Button
            type="button"
            variant="outline"
            size="icon"
            :aria-label="`Hapus program ${index + 1}`"
            :disabled="disabled"
            @click="helpers.removeHighlight(index)"
          >
            <Trash2
              class="size-4"
              aria-hidden="true"
            />
          </Button>
        </div>
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-3"
      >
        <FloatingField
          v-slot="{ componentField }"
          :name="`highlights[${index}].title`"
          label="Nama Program"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="100"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>

        <FloatingField
          v-slot="{ componentField }"
          :name="`highlights[${index}].description`"
          label="Penjelasan Program"
          required
        >
          <FormControl>
            <Textarea
              v-bind="componentField"
              rows="2"
              maxlength="400"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
      </CardContent>
    </Card>
  </div>
</template>
