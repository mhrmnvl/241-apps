<script setup lang="ts">
import { computed } from 'vue'
import { Copy, ExternalLink } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Progress } from '@mts241alikhlash/ui/progress'
import type { LiveRoom } from '../composables/useAllRoomsMonitor'

const props = defineProps<{
  live: LiveRoom
  nowMs: number
  attentionCount: number
}>()

const emit = defineEmits<{
  open: [roomId: string]
  copyToken: [code: string]
}>()

const shortClock = new Intl.DateTimeFormat('id-ID', {
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
})

const subject = computed(() => {
  const counts = new Map<string, number>()
  for (const row of props.live.participants) {
    if (row.subjectName == null || row.subjectName === '') continue
    counts.set(row.subjectName, (counts.get(row.subjectName) ?? 0) + 1)
  }
  const top = [...counts].sort((left, right) => right[1] - left[1])[0]
  return top === undefined ? '-' : top[0]
})

const remaining = computed(() => {
  const examWindow = props.live.meta?.window
  if (examWindow == null) return '-'
  const end = Date.parse(examWindow.endsAt)
  const begin = Date.parse(examWindow.startsAt)
  if (props.nowMs < begin) return 'Belum dimulai'
  const left = Math.floor((end - props.nowMs) / 1000)
  if (left <= 0) return 'Selesai'
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${pad(Math.floor(left / 3600))}:${pad(Math.floor((left % 3600) / 60))}:${pad(left % 60)}`
})

const windowText = computed(() => {
  const examWindow = props.live.meta?.window
  if (examWindow == null) return '-'
  return `${shortClock.format(Date.parse(examWindow.startsAt))} - ${shortClock.format(Date.parse(examWindow.endsAt))}`
})

const progressValue = computed(() => {
  const summary = props.live.meta?.summary
  if (!summary || summary.totalRegistered === 0) return 0
  return (summary.finishedCount / summary.totalRegistered) * 100
})
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">{{ live.room.name }}</CardTitle>
      <Button
        variant="outline"
        size="icon-sm"
        class="shrink-0"
        aria-label="Buka ruang"
        @click="emit('open', live.room.id)"
      >
        <ExternalLink class="size-4" />
      </Button>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <p
        v-if="live.failed"
        class="text-control text-destructive"
      >
        Data ruangan tidak dapat dimuat.
      </p>
      <template v-else>
        <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
          <div class="min-w-0 rounded-md border px-2 py-2 text-center">
            <p class="text-control text-muted-foreground">Token Ruang</p>
            <div
              class="mt-0.5 flex flex-wrap items-center justify-center gap-1"
            >
              <p
                class="whitespace-nowrap text-base font-bold tracking-wider sm:text-lg"
              >
                {{ live.meta?.token?.accessCode ?? '-' }}
              </p>
              <Button
                v-if="live.meta?.token"
                variant="ghost"
                size="icon-sm"
                class="size-7 shrink-0"
                aria-label="Salin token"
                @click="emit('copyToken', live.meta.token.accessCode)"
              >
                <Copy class="size-3.5" />
              </Button>
            </div>
          </div>
          <div class="min-w-0 rounded-md border px-2 py-2 text-center">
            <p class="text-control text-muted-foreground">Sisa Waktu</p>
            <p
              class="mt-0.5 break-words text-base font-bold leading-tight sm:text-lg"
            >
              {{ remaining }}
            </p>
          </div>
        </div>

        <dl class="grid gap-1 text-control">
          <div class="flex justify-between gap-2">
            <dt class="text-muted-foreground">Mata Pelajaran</dt>
            <dd class="text-right font-medium">{{ subject }}</dd>
          </div>
          <div class="flex justify-between gap-2">
            <dt class="text-muted-foreground">Waktu</dt>
            <dd class="text-right">{{ windowText }}</dd>
          </div>
          <div class="flex justify-between gap-2">
            <dt class="text-muted-foreground">Pengawas</dt>
            <dd class="text-right">
              {{ live.room.currentSupervisorName ?? '-' }}
            </dd>
          </div>
          <div class="flex justify-between gap-2">
            <dt class="text-muted-foreground">Teknisi</dt>
            <dd class="text-right">{{ live.room.technicianName ?? '-' }}</dd>
          </div>
        </dl>

        <div
          v-if="live.meta"
          class="space-y-2"
        >
          <div class="flex items-center justify-between text-control">
            <span class="text-muted-foreground">Progress</span>
            <span class="font-medium">
              {{ live.meta.summary.finishedCount }} /
              {{ live.meta.summary.totalRegistered }} selesai
            </span>
          </div>
          <Progress :model-value="progressValue" />
          <dl class="grid grid-cols-4 gap-2 text-center text-control">
            <div>
              <dt class="text-muted-foreground">Belum</dt>
              <dd class="font-semibold">
                {{ live.meta.summary.notStartedCount }}
              </dd>
            </div>
            <div>
              <dt class="text-muted-foreground">Kerja</dt>
              <dd class="font-semibold">
                {{ live.meta.summary.inProgressCount }}
              </dd>
            </div>
            <div>
              <dt class="text-muted-foreground">Selesai</dt>
              <dd class="font-semibold">
                {{ live.meta.summary.finishedCount }}
              </dd>
            </div>
            <div>
              <dt class="text-muted-foreground">Tindakan</dt>
              <dd
                :class="[
                  'font-semibold',
                  attentionCount > 0 && 'text-destructive',
                ]"
              >
                {{ attentionCount }}
              </dd>
            </div>
          </dl>
        </div>
      </template>
    </CardContent>
  </Card>
</template>
