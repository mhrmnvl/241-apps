<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { formatTimeWib } from '@/shared/format'
import type { LetterDetail } from '../types'

const props = defineProps<{
  letter: LetterDetail
}>()

const details = computed(() =>
  props.letter.details.type === 'DISPENSATION' ? props.letter.details : null,
)

const dateRange = computed(() => {
  if (!details.value) return ''
  const start = formatDate(details.value.startDate, 'long')
  const end = formatDate(details.value.endDate, 'long')
  return details.value.startDate === details.value.endDate
    ? start
    : `${start} s.d. ${end}`
})
</script>

<template>
  <div
    v-if="details"
    class="space-y-3"
  >
    <div
      v-if="letter.subjects.length === 1 && letter.subjects[0]"
      data-testid="dispensation-single-subject"
      class="ml-4"
    >
      <table class="border-collapse text-left">
        <tbody>
          <tr>
            <td class="w-40 py-0.5">Nama</td>
            <td class="pr-2">:</td>
            <td class="py-0.5 font-semibold">{{ letter.subjects[0].name }}</td>
          </tr>
          <tr v-if="letter.subjects[0].studentNis">
            <td class="py-0.5">NIS</td>
            <td class="pr-2">:</td>
            <td class="py-0.5 tabular-nums">
              {{ letter.subjects[0].studentNis }}
            </td>
          </tr>
          <tr v-if="letter.subjects[0].classOrRole">
            <td class="py-0.5">Kelas / Jabatan</td>
            <td class="pr-2">:</td>
            <td class="py-0.5">{{ letter.subjects[0].classOrRole }}</td>
          </tr>
          <tr v-if="letter.subjects[0].institution">
            <td class="py-0.5">Instansi</td>
            <td class="pr-2">:</td>
            <td class="py-0.5">{{ letter.subjects[0].institution }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <table
      v-else-if="letter.subjects.length > 1"
      data-testid="dispensation-subjects-table"
      class="w-full border-collapse border border-border text-left text-xs"
    >
      <thead>
        <tr>
          <th class="w-10 border border-border px-2 py-1 text-center">No</th>
          <th class="border border-border px-2 py-1">Nama</th>
          <th class="border border-border px-2 py-1">NIS</th>
          <th class="border border-border px-2 py-1">Kelas / Jabatan</th>
          <th class="border border-border px-2 py-1">Instansi</th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="(subj, idx) in letter.subjects"
          :key="subj.id"
        >
          <td class="border border-border px-2 py-1 text-center tabular-nums">
            {{ idx + 1 }}
          </td>
          <td class="border border-border px-2 py-1 font-medium">
            {{ subj.name }}
          </td>
          <td class="border border-border px-2 py-1 tabular-nums">
            {{ subj.studentNis || '-' }}
          </td>
          <td class="border border-border px-2 py-1">
            {{ subj.classOrRole || '-' }}
          </td>
          <td class="border border-border px-2 py-1">
            {{ subj.institution || '-' }}
          </td>
        </tr>
      </tbody>
    </table>

    <table class="w-full border-collapse border border-border text-left">
      <tbody>
        <tr>
          <th class="w-40 border border-border px-3 py-1.5 font-medium">
            Kegiatan
          </th>
          <td class="border border-border px-3 py-1.5 font-semibold">
            {{ details.activityName }}
          </td>
        </tr>
        <tr>
          <th class="border border-border px-3 py-1.5 font-medium">Tanggal</th>
          <td class="border border-border px-3 py-1.5">{{ dateRange }}</td>
        </tr>
        <tr v-if="details.startTime || details.endTime">
          <th class="border border-border px-3 py-1.5 font-medium">Waktu</th>
          <td class="border border-border px-3 py-1.5 tabular-nums">
            {{ details.startTime ? formatTimeWib(details.startTime) : '-' }}
            s.d.
            {{ details.endTime ? formatTimeWib(details.endTime) : 'Selesai' }}
          </td>
        </tr>
        <tr v-if="details.roleInActivity">
          <th class="border border-border px-3 py-1.5 font-medium">Peran</th>
          <td class="border border-border px-3 py-1.5">
            {{ details.roleInActivity }}
          </td>
        </tr>
        <tr>
          <th class="border border-border px-3 py-1.5 font-medium">
            Keperluan
          </th>
          <td class="border border-border px-3 py-1.5">{{ details.reason }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>
