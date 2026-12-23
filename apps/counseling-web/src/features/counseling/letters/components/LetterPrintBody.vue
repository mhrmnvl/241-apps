<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { formatTimeWib, weekdayOrEmpty } from '@/shared/format'
import type { LetterDetail } from '../types'
import { formatWarningRoman, splitParagraphs } from '../utils/letterTemplates'
import LetterPrintDispensationDetails from './LetterPrintDispensationDetails.vue'

const props = defineProps<{
  letter: LetterDetail
}>()

const bodyParagraphs = computed(() => splitParagraphs(props.letter.bodyText))

const showSingleStudentIdentity = computed(
  () =>
    props.letter.letterType !== 'DISPENSATION' &&
    Boolean(props.letter.studentName),
)
</script>

<template>
  <div class="space-y-4 text-sm leading-relaxed">
    <div
      v-if="bodyParagraphs.length > 0"
      class="space-y-2"
    >
      <p
        v-for="(paragraph, idx) in bodyParagraphs"
        :key="idx"
        class="text-justify"
      >
        {{ paragraph }}
      </p>
    </div>

    <table
      v-if="showSingleStudentIdentity"
      class="ml-4 border-collapse text-left"
    >
      <tbody>
        <tr>
          <td class="w-40 py-0.5 align-top">Nama Santri</td>
          <td class="pr-2 align-top">:</td>
          <td class="py-0.5 font-semibold">{{ letter.studentName }}</td>
        </tr>
        <tr v-if="letter.studentNis">
          <td class="py-0.5 align-top">NIS</td>
          <td class="pr-2 align-top">:</td>
          <td class="py-0.5 tabular-nums">{{ letter.studentNis }}</td>
        </tr>
        <tr v-if="letter.classroomName">
          <td class="py-0.5 align-top">Kelas</td>
          <td class="pr-2 align-top">:</td>
          <td class="py-0.5">{{ letter.classroomName }}</td>
        </tr>
        <tr v-if="letter.birthPlaceDate">
          <td class="py-0.5 align-top">Tempat, Tgl Lahir</td>
          <td class="pr-2 align-top">:</td>
          <td class="py-0.5">{{ letter.birthPlaceDate }}</td>
        </tr>
        <tr v-if="letter.parentName">
          <td class="py-0.5 align-top">Orang Tua / Wali</td>
          <td class="pr-2 align-top">:</td>
          <td class="py-0.5">{{ letter.parentName }}</td>
        </tr>
      </tbody>
    </table>

    <table
      v-if="letter.details.type === 'PARENT_SUMMONS'"
      class="w-full border-collapse border border-border text-left"
    >
      <tbody>
        <tr>
          <th class="w-40 border border-border px-3 py-1.5 font-medium">
            Hari / Tanggal
          </th>
          <td class="border border-border px-3 py-1.5 font-semibold">
            {{
              letter.details.meetingDay ||
              weekdayOrEmpty(letter.details.meetingDate)
                ? `${letter.details.meetingDay || weekdayOrEmpty(letter.details.meetingDate)}, `
                : ''
            }}{{ formatDate(letter.details.meetingDate, 'long') }}
          </td>
        </tr>
        <tr>
          <th class="border border-border px-3 py-1.5 font-medium">Waktu</th>
          <td class="border border-border px-3 py-1.5 tabular-nums">
            {{ formatTimeWib(letter.details.meetingTime) }}
          </td>
        </tr>
        <tr>
          <th class="border border-border px-3 py-1.5 font-medium">Tempat</th>
          <td class="border border-border px-3 py-1.5">
            {{ letter.details.meetingPlace }}
          </td>
        </tr>
        <tr>
          <th class="border border-border px-3 py-1.5 font-medium">
            Keperluan
          </th>
          <td class="border border-border px-3 py-1.5">
            {{ letter.details.purpose }}
          </td>
        </tr>
      </tbody>
    </table>

    <div
      v-else-if="letter.details.type === 'WARNING_LETTER'"
      class="space-y-2 rounded border border-border p-3"
    >
      <p class="font-bold uppercase tracking-wide">
        Surat Peringatan
        {{ formatWarningRoman(letter.details.warningLevel) }} (SP
        {{ formatWarningRoman(letter.details.warningLevel) }})
      </p>
      <p>
        <span class="font-medium">Pasal Pelanggaran:</span>
        {{ letter.details.ethicsArticle }}
      </p>
      <p class="text-justify">{{ letter.details.ethicsDescription }}</p>
      <p
        v-if="letter.details.escalationNote"
        class="text-xs italic"
      >
        Catatan Eskalasi: {{ letter.details.escalationNote }}
      </p>
    </div>

    <div
      v-else-if="letter.details.type === 'STATEMENT_LETTER'"
      class="space-y-3"
    >
      <div class="rounded border border-border p-3">
        <p class="font-medium">
          Dasar Pelanggaran ({{ letter.details.ethicsArticle }}):
        </p>
        <p class="text-justify">{{ letter.details.ethicsDescription }}</p>
      </div>
      <div>
        <p class="font-semibold">Butir Pernyataan &amp; Komitmen:</p>
        <ol class="mt-1 list-decimal space-y-1 pl-6">
          <li
            v-for="(item, idx) in letter.details.commitments"
            :key="idx"
          >
            {{ item }}
          </li>
        </ol>
      </div>
      <p
        v-if="letter.details.consequenceNote"
        class="text-justify font-medium"
      >
        {{ letter.details.consequenceNote }}
      </p>
    </div>

    <LetterPrintDispensationDetails
      v-else-if="letter.details.type === 'DISPENSATION'"
      :letter="letter"
    />

    <div
      v-else-if="letter.details.type === 'ATTENDANCE_NOTICE'"
      class="space-y-2"
    >
      <p>
        Periode Pemantauan:
        <span class="font-semibold">{{ letter.details.periodLabel }}</span>
        ({{ letter.details.academicYearLabel }})
      </p>
      <table class="w-full border-collapse border border-border text-center">
        <thead>
          <tr>
            <th class="border border-border px-3 py-1.5">Kehadiran</th>
            <th class="border border-border px-3 py-1.5">Sakit</th>
            <th class="border border-border px-3 py-1.5">Izin</th>
            <th class="border border-border px-3 py-1.5">Alpa</th>
          </tr>
        </thead>
        <tbody>
          <tr class="font-semibold tabular-nums">
            <td class="border border-border px-3 py-2">
              {{ letter.details.attendancePercent }}%
            </td>
            <td class="border border-border px-3 py-2">
              {{ letter.details.sickDays }} hari
            </td>
            <td class="border border-border px-3 py-2">
              {{ letter.details.excusedDays }} hari
            </td>
            <td class="border border-border px-3 py-2">
              {{ letter.details.absentDays }} hari
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <p
      dir="rtl"
      class="pt-2 text-right text-sm font-semibold"
    >
      {{ letter.letterhead.closingMottoArabic }}
    </p>
  </div>
</template>
