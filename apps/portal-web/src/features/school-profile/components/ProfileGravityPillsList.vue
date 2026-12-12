<script setup lang="ts">
import { Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'

defineProps<{
  pills: readonly string[]
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="text-control font-medium">
          Kapsul Sorotan Opsional ({{ pills.length }} dari maks. 16)
        </p>
        <p class="text-xs text-muted-foreground">
          Bila kosong, kapsul dibuat otomatis dari data live madrasah.
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        :disabled="disabled || pills.length >= 16"
        @click="helpers.addPill"
      >
        <Plus
          class="size-4"
          aria-hidden="true"
        />
        Tambah kapsul sorotan
      </Button>
    </div>

    <p
      v-if="pills.length === 0"
      class="rounded-md border border-dashed p-4 text-center text-xs text-muted-foreground"
    >
      Kapsul sorotan kosong. Halaman publik akan mengisi otomatis dari data live
      madrasah.
    </p>

    <div
      v-for="(_, index) in pills"
      :key="index"
      class="flex items-start gap-2"
    >
      <div class="min-w-0 flex-1">
        <FloatingField
          v-slot="{ componentField }"
          :name="`gravityPills[${index}]`"
          :label="`Kapsul ${index + 1}`"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="50"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
      </div>
      <div class="pt-3">
        <Button
          type="button"
          variant="outline"
          size="icon"
          :aria-label="`Hapus kapsul ${index + 1}`"
          :disabled="disabled"
          @click="helpers.removePill(index)"
        >
          <Trash2
            class="size-4"
            aria-hidden="true"
          />
        </Button>
      </div>
    </div>
  </div>
</template>
