<script setup lang="ts">
import { ref } from 'vue'
import { Download, Inbox, Loader2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { DialogBody } from '@mts241alikhlash/ui/dialog'
import { rdmApi } from '../api/rdmApi'

const props = defineProps<{ teachingAssignmentId: string }>()
const downloading = ref(false)

async function download() {
  if (downloading.value) return
  downloading.value = true
  try {
    await rdmApi.downloadWorkbook(props.teachingAssignmentId, 'sumatif')
  } finally {
    downloading.value = false
  }
}
</script>

<template>
  <DialogBody class="space-y-3">
    <div class="space-y-2 rounded-md border bg-muted/30 p-4 text-center">
      <div
        class="mx-auto flex size-12 items-center justify-center rounded-full bg-success/10 text-success"
      >
        <Inbox />
      </div>
      <p class="font-medium">Ekspor Nilai Penilaian Harian</p>
      <p class="text-muted-foreground">
        Semua nilai penilaian harian kelas ini, satu lembar per penilaian,
        lengkap dengan NIS, NISN, dan nama siswa. File ini juga bisa diisi
        offline lalu diunggah kembali lewat tab Impor.
      </p>
    </div>
    <Button
      class="w-full"
      :disabled="downloading"
      @click="download"
    >
      <Loader2
        v-if="downloading"
        class="animate-spin"
      />
      <Download v-else />
      Ekspor Nilai ke .xlsx
    </Button>
  </DialogBody>
</template>
