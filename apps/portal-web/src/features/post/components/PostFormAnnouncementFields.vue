<script setup lang="ts">
import { ref } from 'vue'
import { Paperclip, Trash2 } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { MediaLibraryDialog, type MediaSelection } from '@/features/media'
import { useDateTimeParts } from '@/shared/composables/useDateTimeParts'

const expiresAt = defineModel<string>('expiresAt', { required: true })
const attachmentFileId = defineModel<string | null>('attachmentFileId', {
  required: true,
})

const pickerOpen = ref(false)

const { date: expiryDate, time: expiryTime } = useDateTimeParts(
  () => expiresAt.value,
  (next) => {
    expiresAt.value = next
  },
  '23:59',
)

function onSelectAttachment(selection: MediaSelection) {
  attachmentFileId.value = selection.fileId
}
</script>

<template>
  <div class="space-y-4 rounded-md border p-4">
    <h2 class="text-sm font-semibold">Pengaturan Pengumuman</h2>

    <div class="grid gap-3 sm:grid-cols-2">
      <div class="space-y-1.5">
        <Label>Berlaku hingga (tanggal)</Label>
        <DatePicker
          v-model="expiryDate"
          placeholder="Pilih tanggal berakhir"
        />
      </div>
      <div class="space-y-1.5">
        <Label for="expiry-time">Jam berakhir (WIB)</Label>
        <Input
          id="expiry-time"
          v-model="expiryTime"
          type="time"
          :disabled="!expiryDate"
        />
      </div>
    </div>

    <div class="space-y-2">
      <Label>Lampiran dokumen (opsional)</Label>
      <div class="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="pickerOpen = true"
        >
          <Paperclip class="size-4" />
          {{ attachmentFileId ? 'Ganti lampiran' : 'Pilih lampiran' }}
        </Button>
        <Button
          v-if="attachmentFileId"
          type="button"
          variant="outline"
          size="sm"
          @click="attachmentFileId = null"
        >
          <Trash2 class="size-4" />
          Hapus lampiran
        </Button>
        <span
          v-if="attachmentFileId"
          class="text-xs text-muted-foreground"
        >
          Lampiran terpasang ({{ attachmentFileId.slice(0, 8) }}…)
        </span>
      </div>
    </div>

    <MediaLibraryDialog
      v-model:open="pickerOpen"
      :require-alt-text="false"
      allow-pdf
      @select="onSelectAttachment"
    />
  </div>
</template>
