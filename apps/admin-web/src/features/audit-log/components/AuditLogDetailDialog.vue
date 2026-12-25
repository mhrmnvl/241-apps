<script setup lang="ts">
import { computed } from 'vue'
import { Clipboard } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import type { AuditLog } from '../types'

const props = defineProps<{ log: AuditLog | null }>()

const open = defineModel<boolean>('open', { required: true })

const details = computed<[label: string, value: string][]>(() => {
  const log = props.log
  if (!log) return []
  return [
    ['Waktu', formatDateTime(log.createdAt, { zone: true })],
    ['Aksi', log.action],
    [
      'Pengguna',
      [log.username, log.userId].filter(Boolean).join(' · ') || 'Sistem',
    ],
    ['Modul / Entitas', log.resource],
    ['ID Resource', log.resourceId ?? '-'],
    ['IP Address', log.ipAddress ?? '-'],
    ['User Agent', log.userAgent ?? '-'],
  ]
})

const formattedMetadata = computed<string | null>(() => {
  const metadata = props.log?.metadata
  if (metadata === null || metadata === undefined) return null
  return JSON.stringify(metadata, null, 2)
})

async function copyMetadata() {
  if (!formattedMetadata.value) return
  try {
    await navigator.clipboard.writeText(formattedMetadata.value)
    toast.success('Metadata disalin ke papan klip')
  } catch {
    toast.error('Gagal menyalin metadata ke papan klip')
  }
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Detail Log Aktivitas</DialogTitle>
        <DialogDescription>
          Rincian log aktivitas sistem dan riwayat perubahan data.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <dl
          class="grid gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2 sm:grid-cols-2"
        >
          <div
            v-for="[label, value] in details"
            :key="label"
            class="flex min-w-0 flex-col gap-0.5"
          >
            <dt class="text-control text-muted-foreground">{{ label }}</dt>
            <dd class="font-medium wrap-break-word">{{ value }}</dd>
          </div>
        </dl>

        <div class="space-y-2">
          <h4 class="text-control font-semibold">Detail Data (Metadata)</h4>
          <pre
            v-if="formattedMetadata"
            class="max-h-80 overflow-auto rounded-md border bg-muted/30 p-4 leading-relaxed select-all"
            >{{ formattedMetadata }}</pre>
          <p
            v-else
            class="text-muted-foreground"
          >
            Tidak ada rincian data metadata untuk aktivitas ini.
          </p>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          @click="open = false"
        >
          Tutup
        </Button>
        <Button
          v-if="formattedMetadata"
          type="button"
          data-testid="copy-audit-metadata"
          @click="copyMetadata"
        >
          <Clipboard class="size-4" />
          Salin JSON
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
