<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{
  canEdit: boolean
  canImport: boolean
}>()

const emit = defineEmits<{
  createFirst: []
  importFile: []
  takeFromOther: []
}>()
</script>

<template>
  <div class="space-y-3 py-2">
    <p class="text-control text-muted-foreground">
      {{
        canEdit
          ? 'Paket ini belum berisi soal. Mulai dari salah satu cara berikut.'
          : 'Paket ini belum berisi soal dan tidak bisa Anda ubah.'
      }}
    </p>
    <div
      v-if="canEdit"
      class="flex flex-wrap items-center justify-center gap-2"
    >
      <Button
        size="sm"
        @click="emit('createFirst')"
      >
        Buat soal pertama
      </Button>
      <Button
        v-if="canImport"
        variant="outline"
        size="sm"
        @click="emit('importFile')"
      >
        Impor Excel/Word
      </Button>
      <Button
        variant="outline"
        size="sm"
        @click="emit('takeFromOther')"
      >
        Ambil dari paket lain
      </Button>
    </div>
  </div>
</template>
