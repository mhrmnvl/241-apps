<script setup lang="ts">
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { SchoolProfileRef } from '@/features/counseling/references/types'
import type { Incident, IncidentDetail } from '../types'

type SlipIncident = Pick<
  Incident | IncidentDetail,
  | 'studentNameSnapshot'
  | 'studentNisSnapshot'
  | 'classroomNameSnapshot'
  | 'occurredOn'
  | 'occurredTime'
  | 'summary'
  | 'actionTaken'
  | 'recordedByName'
>

const props = defineProps<{
  incident: SlipIncident
  schoolProfile?: SchoolProfileRef | null
}>()

const madrasahName = computed(
  () => props.schoolProfile?.name || 'MTs Persis 241 Al-Ikhlash',
)

const arrivalTime = computed(() => {
  const formatted = formatTime(props.incident.occurredTime)
  return formatted === '-' ? '-' : `${formatted} WIB`
})

function handlePrint() {
  if (typeof window.print === 'function') {
    window.print()
  }
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex justify-end print:hidden">
      <Button
        type="button"
        data-testid="print-tardiness-slip"
        @click="handlePrint"
      >
        <Printer aria-hidden="true" />
        Cetak Slip
      </Button>
    </div>

    <div
      data-testid="tardiness-entry-slip"
      class="tardiness-slip rounded-md border border-border bg-card p-6 text-card-foreground shadow-xs print:border-foreground print:shadow-none"
    >
      <div class="border-b border-border pb-3 text-center">
        <p
          class="text-xs font-semibold uppercase tracking-wide text-muted-foreground"
        >
          {{ madrasahName }}
        </p>
        <h3 class="mt-1 text-base font-bold uppercase tracking-wider">
          SLIP IZIN MASUK KELAS
        </h3>
      </div>

      <dl class="mt-4 grid gap-3 text-sm sm:grid-cols-2">
        <div>
          <dt class="text-xs text-muted-foreground">Nama Santri</dt>
          <dd class="font-semibold">{{ incident.studentNameSnapshot }}</dd>
        </div>
        <div>
          <dt class="text-xs text-muted-foreground">NIS / Kelas</dt>
          <dd class="font-medium tabular-nums">
            {{ incident.studentNisSnapshot ?? '-' }} ·
            {{ incident.classroomNameSnapshot ?? '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-xs text-muted-foreground">Tanggal</dt>
          <dd class="font-medium">
            {{ formatDate(incident.occurredOn, 'long') }}
          </dd>
        </div>
        <div>
          <dt class="text-xs text-muted-foreground">Jam Datang</dt>
          <dd class="font-semibold tabular-nums">{{ arrivalTime }}</dd>
        </div>
        <div class="sm:col-span-2">
          <dt class="text-xs text-muted-foreground">Alasan Keterlambatan</dt>
          <dd class="font-medium">{{ incident.summary }}</dd>
        </div>
        <div
          v-if="incident.actionTaken"
          class="sm:col-span-2"
        >
          <dt class="text-xs text-muted-foreground">Catatan Petugas Piket</dt>
          <dd>{{ incident.actionTaken }}</dd>
        </div>
      </dl>

      <div
        class="mt-6 grid grid-cols-2 gap-6 border-t border-border pt-4 text-center text-xs"
      >
        <div>
          <p class="text-muted-foreground">Petugas Piket</p>
          <div class="h-14" />
          <p class="font-semibold">
            {{ incident.recordedByName ?? 'Petugas Piket' }}
          </p>
        </div>
        <div>
          <p class="text-muted-foreground">Guru Kelas / Pengajar</p>
          <div class="h-14" />
          <p class="font-semibold">Guru Kelas</p>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
@media print {
  .tardiness-slip {
    max-width: 148mm;
    margin: 0 auto;
    page-break-inside: avoid;
  }
}
</style>
