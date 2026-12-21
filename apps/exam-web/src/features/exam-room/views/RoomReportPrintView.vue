<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Printer } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { provideCardHeader } from '../components/cardHeader'
import RoomReportDocument from '../components/RoomReportDocument.vue'
import { examRoomService } from '../services/examRoomService'
import type { RoomMonitorMeta, RoomReport } from '../types'

const route = useRoute()
const router = useRouter()

const roomId = computed(() => String(route.params.roomId ?? ''))
const slotId = computed(() => String(route.params.slotId ?? ''))

const report = ref<RoomReport | null>(null)
const meta = ref<RoomMonitorMeta | null>(null)
const event = ref<ExamEvent | null>(null)
provideCardHeader(event)
const error = ref<string | null>(null)
const loading = ref(false)

function goBack() {
  if (typeof window !== 'undefined' && window.history.length > 1) router.back()
  else void router.push('/exam/reports')
}

function print() {
  document.body.classList.add('printing-report')
  window.print()
  document.body.classList.remove('printing-report')
}

async function load() {
  loading.value = true
  error.value = null
  try {
    const [reportResult, rosterResult] = await Promise.all([
      examRoomService.loadReport(roomId.value, slotId.value),
      examRoomService.loadRoster(roomId.value, slotId.value),
    ])
    meta.value = rosterResult.meta
    const events = await examEventService.loadAllEvents()
    event.value = events.success
      ? (events.data.find(
          (item) => item.id === rosterResult.meta?.room.eventId,
        ) ?? null)
      : null
    if (reportResult.success) {
      report.value = reportResult.data
    } else {
      report.value = null
      error.value = reportResult.error
    }
  } catch {
    report.value = null
    error.value = 'Dokumen tidak dapat dimuat. Periksa koneksi lalu coba lagi.'
  } finally {
    loading.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="print-body flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div class="flex items-center gap-3">
            <BackButton
              label="Kembali"
              @click="goBack"
            />
            <CardTitle size="lg">Cetak Berita Acara</CardTitle>
          </div>
          <Button
            :disabled="loading || report === null"
            @click="print"
          >
            <Printer class="size-4" />
            Cetak A4
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div
          v-if="error"
          class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-control text-destructive"
          role="alert"
        >
          <p>{{ error }}</p>
          <Button
            class="mt-2"
            variant="outline"
            :disabled="loading"
            @click="load"
          >
            Coba lagi
          </Button>
        </div>

        <p
          v-else-if="loading"
          class="text-control text-muted-foreground"
        >
          Menyiapkan dokumen...
        </p>

        <RoomReportDocument
          v-else-if="report && meta"
          :report="report"
          :room="{
            name: meta.room.name,
            currentSupervisorName: meta.room.currentSupervisorName ?? null,
            technicianName: meta.room.technicianName ?? null,
          }"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
