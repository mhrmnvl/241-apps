<script setup lang="ts">
import { formatTime } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import LetterheadKop from '@/features/exam-room/components/LetterheadKop.vue'
import { useCardHeader } from '@/features/exam-room/components/cardHeader'
import {
  paginateAttendanceStudents,
  pairAttendanceRows,
  type AttendanceStudent,
} from './attendanceSheet'

const header = useCardHeader()

const props = withDefaults(
  defineProps<{
    roomName: string
    date: string
    packages: string
    startsAt: string
    endsAt: string
    students: AttendanceStudent[]
    paginate?: boolean
    stacked?: boolean
    supervisorName?: string | null
    technicianName?: string | null
  }>(),
  {
    paginate: true,
    stacked: false,
    supervisorName: null,
    technicianName: null,
  },
)

const sheets = computed(() =>
  paginateAttendanceStudents(props.students, props.paginate),
)
</script>

<template>
  <div
    :class="
      stacked
        ? 'space-y-6 break-after-page last:break-after-auto'
        : 'print-stack space-y-6'
    "
  >
    <section
      v-for="(sheet, sheetIndex) in sheets"
      :key="sheetIndex"
      class="print-room"
    >
      <div class="print-sheet space-y-1">
        <template v-if="sheet.isFirst">
          <LetterheadKop />
          <div class="space-y-0.5">
            <p class="sheet-title">Daftar Hadir Peserta</p>
            <p class="sheet-subtitle">{{ header.title }}</p>
            <p class="sheet-subtitle">{{ header.period }}</p>
          </div>
          <table class="sheet-meta">
            <colgroup>
              <col class="meta-label" />
              <col class="meta-colon" />
              <col class="meta-value" />
              <col class="meta-label-right" />
              <col class="meta-colon" />
              <col class="meta-value-right" />
            </colgroup>
            <tbody>
              <tr>
                <td class="sheet-label">Hari, Tanggal</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ date }}</td>
                <td class="sheet-label">Mata Pelajaran</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ packages }}</td>
              </tr>
              <tr>
                <td class="sheet-label">Mulai</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ formatTime(startsAt) }}</td>
                <td class="sheet-label">Ruangan</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ roomName }}</td>
              </tr>
              <tr>
                <td class="sheet-label">Selesai</td>
                <td class="sheet-colon">:</td>
                <td class="sheet-value">{{ formatTime(endsAt) }}</td>
              </tr>
            </tbody>
          </table>
        </template>

        <table
          v-if="sheet.students.length > 0 || sheet.isFirst"
          class="sheet-table"
        >
          <colgroup>
            <col class="col-no" />
            <col class="col-number" />
            <col class="col-name" />
            <col class="col-class" />
            <col class="col-sign" />
            <col class="col-sign" />
          </colgroup>
          <thead>
            <tr>
              <th class="col-no">No</th>
              <th class="col-number is-center">Nomor Peserta</th>
              <th class="col-name is-left">Nama Peserta</th>
              <th class="col-class">Kelas</th>
              <th
                class="col-sign"
                colspan="2"
              >
                Tanda Tangan
              </th>
            </tr>
          </thead>
          <tbody>
            <template
              v-for="(pair, pairIndex) in pairAttendanceRows(sheet)"
              :key="pairIndex"
            >
              <tr>
                <td class="col-no text-center">{{ pair.oddNumber }}</td>
                <td class="col-number is-center">
                  {{ pair.odd.participantNumber ?? '-' }}
                </td>
                <td class="col-name">{{ pair.odd.name ?? '-' }}</td>
                <td class="col-class is-center">
                  {{ pair.odd.classroomName ?? '-' }}
                </td>
                <td
                  class="sign-cell sign-left"
                  :rowspan="pair.even === null ? 1 : 2"
                >
                  {{ pair.oddNumber }}.
                </td>
                <td
                  class="sign-cell sign-right"
                  :rowspan="pair.even === null ? 1 : 2"
                >
                  {{ pair.evenNumber }}.
                </td>
              </tr>
              <tr v-if="pair.even !== null">
                <td class="col-no text-center">{{ pair.evenNumber }}</td>
                <td class="col-number is-center">
                  {{ pair.even.participantNumber ?? '-' }}
                </td>
                <td class="col-name">{{ pair.even.name ?? '-' }}</td>
                <td class="col-class is-center">
                  {{ pair.even.classroomName ?? '-' }}
                </td>
              </tr>
            </template>
          </tbody>
        </table>

        <div
          v-if="sheet.showSignatures"
          class="sheet-signatures"
        >
          <div class="sheet-signature">
            <p>Pengawas Ruangan</p>
            <div class="sheet-signature-space" />
            <p class="sheet-signature-name">{{ supervisorName ?? '' }}</p>
          </div>
          <div class="sheet-signature">
            <p>Teknisi Ruangan</p>
            <div class="sheet-signature-space" />
            <p class="sheet-signature-name">{{ technicianName ?? '' }}</p>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped src="./attendance-sheet.css" />
