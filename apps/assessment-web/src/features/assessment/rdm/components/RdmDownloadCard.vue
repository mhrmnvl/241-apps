<script setup lang="ts">
import { ref } from 'vue'
import { Download, Inbox, Loader2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { DialogBody, DialogFooter } from '@mts241alikhlash/ui/dialog'
import { rdmApi } from '../api/rdmApi'

const props = defineProps<{ teachingAssignmentId: string }>()
const downloading = ref(false)

async function download() {
  if (downloading.value) return
  downloading.value = true
  try {
    await rdmApi.downloadWorkbook(props.teachingAssignmentId, 'summative')
  } finally {
    downloading.value = false
  }
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <DialogBody>
      <div class="space-y-2 rounded-md border bg-muted/30 p-4 text-center">
        <div
          class="mx-auto flex size-10 items-center justify-center rounded-full bg-success-soft text-success"
        >
          <Inbox class="size-5" />
        </div>
        <p class="font-medium">Ekspor Nilai Sumatif</p>
        <p class="text-muted-foreground">
          Unduh seluruh nilai sumatif kelas ini dalam format Excel (.xlsx). File
          dapat diedit secara luring dan diunggah kembali melalui tab Impor.
        </p>
      </div>
    </DialogBody>

    <DialogFooter standard>
      <Button
        type="button"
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
    </DialogFooter>
  </div>
</template>
