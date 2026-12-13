<script setup lang="ts">
import { eventLabel, type RoomReport } from '../types'

defineProps<{
  title: string
  longDate: string
  report: RoomReport
  room: {
    name: string
    currentSupervisorName: string | null
    technicianName: string | null
  }
}>()

const dateTimeFormat = new Intl.DateTimeFormat('id-ID', {
  dateStyle: 'medium',
  timeStyle: 'short',
})
</script>

<template>
  <section class="space-y-1">
    <p>Catatan selama pelaksanaan {{ title }}* :</p>
    <template v-if="report.auditLogs.length === 0 && !report.incidentNotes">
      <div
        v-for="line in 3"
        :key="line"
        class="note-line"
      />
    </template>
    <template v-else>
      <ol class="list-decimal space-y-1 pl-6">
        <li
          v-for="entry in report.auditLogs"
          :key="entry.id"
        >
          {{ dateTimeFormat.format(new Date(entry.createdAt)) }}:
          {{ eventLabel(entry.action) }} — {{ entry.reason }}
        </li>
        <li
          v-for="note in report.fieldNotes"
          :key="note.id"
        >
          {{ dateTimeFormat.format(new Date(note.recordedAt)) }}:
          {{ note.studentName ?? 'Siswa' }} ({{ note.category }}) —
          {{ note.note }}
        </li>
      </ol>
      <p
        v-if="report.incidentNotes"
        class="pl-4"
      >
        Catatan pengawas: {{ report.incidentNotes }}
      </p>
    </template>
  </section>

  <p class="leading-relaxed">Berita acara ini dibuat dengan sungguh-sungguh.</p>

  <section class="space-y-3 pt-4">
    <p class="text-right">Bandung, {{ longDate }}</p>
    <p class="text-center">Yang membuat berita acara:</p>
    <div class="flex justify-between gap-6">
      <div class="w-2/5 text-center">
        <p>Pengawas Ruangan</p>
        <div class="h-16" />
        <p class="pt-1">
          <span v-if="room.currentSupervisorName">{{
            room.currentSupervisorName
          }}</span>
          <span
            v-else
            class="blank-name"
          />
        </p>
      </div>
      <div class="w-2/5 text-center">
        <p>Teknisi Ruangan</p>
        <div class="h-16" />
        <p class="pt-1">
          <span v-if="room.technicianName">{{ room.technicianName }}</span>
          <span
            v-else
            class="blank-name"
          />
        </p>
      </div>
    </div>
  </section>

  <section class="space-y-1 pt-4">
    <p class="font-semibold">Keterangan:</p>
    <p>
      *: Diisi apabila terjadi hal-hal lain seperti kendala teknis,
      ketidakhadiran peserta, pelanggaran tata tertib, dan sebagainya.
    </p>
  </section>
</template>

<style scoped>
.note-line {
  border-bottom: 1px solid currentColor;
  height: 1.7em;
}

.blank-name {
  display: block;
  min-height: 1.4em;
}
</style>
