<script setup lang="ts">
import { computed } from 'vue'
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
import { ATTENDANCE_STATUS_LABEL } from '../constants/attendanceStatus'
import type { Attendance } from '../types'

const props = defineProps<{
  open: boolean
  date: Date | string | null
  attendances: Attendance[]
}>()

const emit = defineEmits<{ 'update:open': [value: boolean] }>()

const dayName = computed(() => {
  if (!props.date) return '-'
  const d = new Date(props.date)
  if (Number.isNaN(d.getTime())) return '-'
  return d.toLocaleDateString('id-ID', { weekday: 'long' })
})

const formattedDate = computed(() => {
  if (!props.date) return '-'
  const d = new Date(props.date)
  if (Number.isNaN(d.getTime())) return '-'
  return d.toLocaleDateString('id-ID', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(val) => emit('update:open', val)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Detail Kehadiran</DialogTitle>
        <DialogDescription>
          Rincian kehadiran siswa pada tanggal {{ formattedDate }}.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <dl
          class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
        >
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Hari</dt>
            <dd class="font-medium">{{ dayName }}</dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Tanggal</dt>
            <dd class="font-medium">{{ formattedDate }}</dd>
          </div>
        </dl>

        <div class="space-y-2 text-control">
          <div class="space-y-1">
            <p class="font-medium text-muted-foreground">Kehadiran</p>
            <div v-if="attendances.length === 1">
              <span class="font-medium">
                {{
                  ATTENDANCE_STATUS_LABEL[attendances[0].status] ??
                  attendances[0].status
                }}
              </span>
            </div>
            <div
              v-else-if="attendances.length > 1"
              class="space-y-1"
            >
              <div
                v-for="(att, idx) in attendances"
                :key="att.id ?? idx"
                class="flex items-center gap-1.5"
              >
                <span class="font-medium">
                  {{ ATTENDANCE_STATUS_LABEL[att.status] ?? att.status }}
                </span>
              </div>
            </div>
            <p
              v-else
              class="text-muted-foreground"
            >
              -
            </p>
          </div>

          <div class="space-y-1">
            <p class="font-medium text-muted-foreground">Catatan</p>
            <p
              v-if="attendances.length === 1"
              class="break-words"
            >
              {{ attendances[0].note || '-' }}
            </p>
            <div
              v-else-if="attendances.length > 1"
              class="space-y-1"
            >
              <div
                v-for="(att, idx) in attendances"
                :key="att.id ?? idx"
              >
                <span>{{ att.note || '-' }}</span>
              </div>
            </div>
            <p
              v-else
              class="text-muted-foreground"
            >
              -
            </p>
          </div>
        </div>
      </DialogBody>

      <DialogFooter standard>
        <Button
          variant="outline"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
