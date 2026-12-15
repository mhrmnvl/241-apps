<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { assessmentTypeLabel } from '@/features/assessment/assessment-item'
import type { RaporScoreRow, ReportCardSubjectDto } from '../types'

defineProps<{
  subjects: ReportCardSubjectDto[]
  scores: RaporScoreRow[]
}>()

function formatScore(val: number | null): string {
  if (val === null || val === undefined) return '-'
  return Number(val).toFixed(1)
}
</script>

<template>
  <div class="space-y-2">
    <h4 class="text-control font-semibold">Nilai Akhir per Mata Pelajaran</h4>
    <p class="text-control text-muted-foreground">
      Angka yang tercetak di rapor. Dibekukan saat rapor dibuat, jadi tidak
      berubah walau KKM atau bobot diubah kemudian.
    </p>

    <p
      v-if="subjects.length === 0"
      class="text-control text-muted-foreground py-4 text-center"
    >
      Belum ada mata pelajaran yang dinilai.
    </p>

    <div
      v-else
      class="rounded-md border bg-card overflow-x-auto"
    >
      <table class="w-full text-control">
        <thead class="bg-table-header text-left">
          <tr>
            <th class="px-3 py-1.5 font-medium">Mata Pelajaran</th>
            <th class="px-3 py-1.5 font-medium text-right">KKM</th>
            <th class="px-3 py-1.5 font-medium text-right">Nilai</th>
            <th class="px-3 py-1.5 font-medium text-center">Predikat</th>
            <th class="px-3 py-1.5 font-medium">Status</th>
          </tr>
        </thead>
        <tbody class="divide-y">
          <tr
            v-for="(subject, idx) in subjects"
            :key="subject.subjectId"
            :class="idx % 2 === 0 ? 'bg-card' : 'bg-table-stripe'"
          >
            <td class="px-3 py-1.5 font-medium">{{ subject.subjectName }}</td>
            <td class="px-3 py-1.5 text-right text-muted-foreground">
              {{ subject.passingScore }}
            </td>
            <td class="px-3 py-1.5 text-right font-semibold">
              {{ Number(subject.score).toFixed(2) }}
            </td>
            <td class="px-3 py-1.5 text-center">
              <span class="font-semibold">{{ subject.predicate }}</span>
              <span class="ml-1 text-muted-foreground">
                {{ subject.description }}
              </span>
            </td>
            <td class="px-3 py-1.5">
              <Badge :variant="subject.isComplete ? 'success' : 'destructive'">
                {{ subject.isComplete ? 'Tuntas' : 'Belum Tuntas' }}
              </Badge>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>

  <div class="space-y-2">
    <h4 class="text-control font-semibold">Rincian Nilai</h4>

    <p
      v-if="scores.length === 0"
      class="text-control text-muted-foreground py-4 text-center"
    >
      Belum ada data nilai.
    </p>

    <div
      v-else
      class="rounded-md border bg-card overflow-x-auto"
    >
      <table class="w-full text-control">
        <thead class="bg-table-header text-left">
          <tr>
            <th class="px-3 py-1.5 font-medium">Komponen</th>
            <th class="px-3 py-1.5 font-medium">Jenis</th>
            <th class="px-3 py-1.5 font-medium text-right">Bobot</th>
            <th class="px-3 py-1.5 font-medium text-right">Nilai</th>
          </tr>
        </thead>
        <tbody class="divide-y">
          <tr
            v-for="(score, idx) in scores"
            :key="idx"
            :class="idx % 2 === 0 ? 'bg-card' : 'bg-table-stripe'"
          >
            <td class="px-3 py-1.5 font-medium">{{ score.subject }}</td>
            <td class="px-3 py-1.5">{{ assessmentTypeLabel(score.type) }}</td>
            <td class="px-3 py-1.5 text-right">{{ score.weight }}</td>
            <td class="px-3 py-1.5 text-right">
              {{ formatScore(score.score) }}
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
