<script setup lang="ts">
import { computed } from 'vue'
import type { RoomReport } from '../types'
import { useCardHeader } from './cardHeader'
import LetterheadKop from './LetterheadKop.vue'
import {
  buildReportLines,
  capitalizeWords,
  offlineSubjectsOf,
  onlineSubjectsOf,
  reportClock,
  spellNumber,
} from './roomReportFormatters'
import RoomReportNotesSection from './RoomReportNotesSection.vue'

const header = useCardHeader()

const props = defineProps<{
  report: RoomReport
  room: {
    name: string
    currentSupervisorName: string | null
    technicianName: string | null
  }
}>()

const longDay = computed(() =>
  new Intl.DateTimeFormat('id-ID', { weekday: 'long' }).format(
    new Date(props.report.slot.startsAt),
  ),
)
const longDate = computed(() =>
  new Intl.DateTimeFormat('id-ID', { dateStyle: 'long' }).format(
    new Date(props.report.slot.startsAt),
  ),
)
const yearWord = computed(() =>
  capitalizeWords(
    spellNumber(new Date(props.report.slot.startsAt).getFullYear()),
  ),
)
const startClock = computed(() => reportClock(props.report.slot.startsAt))
const endClock = computed(() => reportClock(props.report.slot.endsAt))
const onlineSubjects = computed(() => onlineSubjectsOf(props.report.schedules))
const offlineSubjects = computed(() =>
  offlineSubjectsOf(props.report.schedules),
)
const lines = computed(() => buildReportLines(props.report.schedules))
const registered = computed(() =>
  props.report.schedules.reduce((sum, row) => sum + row.registeredCount, 0),
)
const registeredWord = computed(() => spellNumber(registered.value))
</script>

<template>
  <div
    class="exam-report mx-auto w-full min-w-0 max-w-[210mm] space-y-1 overflow-x-hidden bg-white text-black"
  >
    <LetterheadKop />

    <div class="report-heading">
      <p class="report-title">Berita Acara Pelaksanaan</p>
    </div>

    <div class="space-y-4">
      <p class="text-justify leading-relaxed">
        Pada hari ini, {{ longDay }}, tanggal {{ longDate }}, tahun
        {{ yearWord }}, telah dilaksanakan {{ header.title }}
        {{ header.period }} dari pukul {{ startClock }} sampai dengan pukul
        {{ endClock }} WIB di {{ header.school }}.
      </p>

      <table class="w-max border-collapse">
        <tbody>
          <tr>
            <td class="pr-3 align-top">Ruang</td>
            <td class="pr-3 align-top">:</td>
            <td class="align-top">{{ room.name }}</td>
          </tr>
          <tr>
            <td class="pr-3 align-top">Jumlah peserta seharusnya</td>
            <td class="pr-3 align-top">:</td>
            <td class="align-top">
              {{ registered }} ({{ registeredWord }}) orang
            </td>
          </tr>
          <tr>
            <td class="pr-3 align-top">Jumlah peserta hadir</td>
            <td class="pr-3 align-top">:</td>
            <td class="align-top">
              <span class="blank" /> (<span class="blank blank-word" />) orang
            </td>
          </tr>
          <tr>
            <td class="pr-3 align-top">Jumlah peserta tidak hadir</td>
            <td class="pr-3 align-top">:</td>
            <td class="align-top">
              <span class="blank" /> (<span class="blank blank-word" />) orang
            </td>
          </tr>
        </tbody>
      </table>

      <table class="lines">
        <thead>
          <tr>
            <th>Mata Pelajaran</th>
            <th>Mulai</th>
            <th>Selesai</th>
            <th>Peserta</th>
            <th>Hadir</th>
            <th>Tidak Hadir</th>
            <th>Mengerjakan</th>
            <th>Menyerahkan</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="line in lines"
            :key="line.key"
            data-row
          >
            <td class="is-left">
              {{ line.title }}
              <span
                v-if="line.offline"
                class="mode"
              >
                Offline<template v-if="line.kind"> - {{ line.kind }}</template>
              </span>
            </td>
            <td data-cell="startsAt">{{ line.startsAt }}</td>
            <td data-cell="endsAt">{{ line.endsAt }}</td>
            <td data-cell="registered">{{ line.registered }}</td>
            <td data-cell="present">{{ line.present }}</td>
            <td data-cell="absent">{{ line.absent }}</td>
            <td data-cell="started">{{ line.started }}</td>
            <td data-cell="submitted">{{ line.submitted }}</td>
          </tr>
        </tbody>
      </table>

      <p
        v-if="onlineSubjects"
        class="text-justify leading-relaxed"
      >
        Ujian dilaksanakan menggunakan aplikasi ujian madrasah. Peserta
        mengerjakan ujian mata pelajaran {{ onlineSubjects }} melalui akun
        masing-masing dan mengumpulkan jawaban secara daring. Token ujian
        diumumkan oleh pengawas ruangan pada saat ujian dimulai.
      </p>
      <p
        v-if="offlineSubjects"
        class="text-justify leading-relaxed"
      >
        Ujian mata pelajaran {{ offlineSubjects }} dilaksanakan secara luring
        tanpa aplikasi.
      </p>

      <RoomReportNotesSection
        :title="header.title"
        :long-date="longDate"
        :report="report"
        :room="room"
      />
    </div>
  </div>
</template>

<style scoped>
.exam-report {
  font-family: 'Book Antiqua', 'Palatino Linotype', Palatino, serif;
  font-size: 11pt;
  line-height: 1.4;
}

.lines {
  width: 100%;
  border-collapse: collapse;
  font-size: 9pt;
}

.lines th,
.lines td {
  border: 0.3mm solid currentColor;
  padding: 1mm 1.5mm;
  text-align: center;
}

.lines .is-left {
  text-align: left;
}

.mode {
  display: block;
  font-size: 8pt;
}

.blank {
  display: inline-block;
  min-width: 12mm;
  border-bottom: 1px solid currentColor;
}

.blank-word {
  min-width: 28mm;
}

.report-heading {
  text-align: center;
  text-transform: uppercase;
}

.report-title {
  font-size: 13pt;
  font-weight: 700;
  text-decoration: underline;
}
</style>
