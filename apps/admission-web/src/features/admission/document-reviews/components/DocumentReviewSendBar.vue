<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'

defineProps<{
  editable: boolean
  canSend: boolean
  undecided: number
  rejected: number
  acting: boolean
}>()

const emit = defineEmits<{
  openNote: []
  openSend: []
}>()
</script>

<template>
  <Card v-if="editable">
    <CardContent
      variant="standard"
      class="flex flex-wrap items-center justify-between gap-3"
    >
      <p class="text-sm text-muted-foreground">
        <template v-if="undecided > 0">
          Masih ada {{ undecided }} berkas yang belum diputuskan.
        </template>
        <template v-else-if="rejected > 0">
          Semua berkas sudah diperiksa ({{ rejected }} ditolak). Siap kirim
          hasil ke pendaftar.
        </template>
        <template v-else>
          Semua berkas disetujui. Siap kirim hasil ke pendaftar.
        </template>
      </p>

      <div class="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          variant="outline"
          data-test="open-data-note"
          :disabled="acting"
          @click="emit('openNote')"
        >
          Minta Perbaikan Data
        </Button>
        <Button
          type="button"
          data-test="open-send"
          :disabled="acting || !canSend"
          @click="emit('openSend')"
        >
          Kirim Hasil
        </Button>
      </div>
    </CardContent>
  </Card>
</template>
