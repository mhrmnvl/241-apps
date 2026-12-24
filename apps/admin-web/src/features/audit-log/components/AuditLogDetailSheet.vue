<script setup lang="ts">
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import {
  Calendar,
  CheckCircle2,
  Clipboard,
  FileJson,
  Network,
  Terminal,
  User,
} from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { ScrollArea } from '@mts241alikhlash/ui/scroll-area'
import { Separator } from '@mts241alikhlash/ui/separator'
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from '@mts241alikhlash/ui/sheet'
import type { AuditLog } from '../types'
import { getActionBadgeVariant } from './auditLogColumns'

const props = defineProps<{
  open: boolean
  log: AuditLog | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const sheetOpen = computed({
  get: () => props.open,
  set: (value: boolean) => emit('update:open', value),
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
  <Sheet v-model:open="sheetOpen">
    <SheetContent class="flex w-full flex-col border-l p-0 sm:max-w-lg">
      <SheetHeader class="shrink-0 border-b bg-muted/20 px-6 py-4">
        <SheetTitle class="text-lg font-semibold">
          Detail Log Aktivitas
        </SheetTitle>
        <SheetDescription>
          Rincian log aktivitas sistem dan riwayat perubahan data.
        </SheetDescription>
      </SheetHeader>

      <ScrollArea class="min-h-0 flex-1">
        <div
          v-if="log"
          class="space-y-4 p-6"
        >
          <div class="flex items-center justify-between gap-2">
            <Badge
              :variant="getActionBadgeVariant(log.action)"
              class="font-semibold"
            >
              {{ log.action }}
            </Badge>
            <div class="flex items-center gap-1 text-xs text-muted-foreground">
              <Calendar class="size-3.5" />
              {{ formatDateTime(log.createdAt, { zone: true }) }}
            </div>
          </div>

          <Separator />

          <div class="grid grid-cols-1 gap-4 text-sm">
            <div class="grid grid-cols-3 items-start gap-2">
              <span
                class="flex items-center gap-1 text-xs font-semibold text-muted-foreground"
              >
                <User class="size-3.5" />
                Pengguna
              </span>
              <span class="col-span-2 break-all font-mono text-xs font-medium">
                {{
                  [log.username, log.userId].filter(Boolean).join(' · ') ||
                  'Sistem'
                }}
              </span>
            </div>

            <div class="grid grid-cols-3 items-start gap-2">
              <span
                class="flex items-center gap-1 text-xs font-semibold text-muted-foreground"
              >
                <FileJson class="size-3.5" />
                Modul / Entitas
              </span>
              <span class="col-span-2">
                <Badge variant="secondary">{{ log.resource }}</Badge>
              </span>
            </div>

            <div
              v-if="log.resourceId"
              class="grid grid-cols-3 items-start gap-2"
            >
              <span
                class="flex items-center gap-1 text-xs font-semibold text-muted-foreground"
              >
                <CheckCircle2 class="size-3.5" />
                ID Resource
              </span>
              <span
                class="col-span-2 break-all font-mono text-xs text-muted-foreground"
              >
                {{ log.resourceId }}
              </span>
            </div>

            <div class="grid grid-cols-3 items-start gap-2">
              <span
                class="flex items-center gap-1 text-xs font-semibold text-muted-foreground"
              >
                <Network class="size-3.5" />
                IP Address
              </span>
              <span class="col-span-2 text-xs">
                {{ log.ipAddress ?? '-' }}
              </span>
            </div>

            <div class="grid grid-cols-3 items-start gap-2">
              <span
                class="flex items-center gap-1 text-xs font-semibold text-muted-foreground"
              >
                <Terminal class="size-3.5" />
                User Agent
              </span>
              <span
                class="col-span-2 break-words text-xs leading-relaxed text-muted-foreground"
              >
                {{ log.userAgent ?? '-' }}
              </span>
            </div>
          </div>

          <Separator />

          <div class="space-y-3">
            <div class="flex items-center justify-between gap-2">
              <span
                class="flex items-center gap-1 text-xs font-semibold text-muted-foreground"
              >
                <FileJson class="size-3.5" />
                Detail Data (Metadata)
              </span>
              <Button
                v-if="formattedMetadata"
                type="button"
                variant="ghost"
                size="sm"
                data-testid="copy-audit-metadata"
                class="gap-1"
                @click="copyMetadata"
              >
                <Clipboard class="size-3.5" />
                Salin JSON
              </Button>
            </div>

            <div class="overflow-hidden rounded-xl border bg-muted/40">
              <pre
                v-if="formattedMetadata"
                class="max-h-[350px] overflow-auto p-4 text-xs leading-relaxed text-foreground select-all"
                >{{ formattedMetadata }}</pre>
              <div
                v-else
                class="p-6 text-center text-xs text-muted-foreground"
              >
                Tidak ada rincian data metadata untuk aktivitas ini.
              </div>
            </div>
          </div>
        </div>
      </ScrollArea>

      <div class="flex shrink-0 justify-end border-t bg-background p-4">
        <Button
          type="button"
          variant="outline"
          @click="sheetOpen = false"
        >
          Tutup
        </Button>
      </div>
    </SheetContent>
  </Sheet>
</template>
