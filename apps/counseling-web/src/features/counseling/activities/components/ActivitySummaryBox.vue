<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatCounselingDate } from '@/shared/format'
import {
  ACTIVITY_CATEGORY_LABELS,
  ACTIVITY_STATUS_LABELS,
  ACTIVITY_STATUS_VARIANTS,
} from '@/shared/labels'
import type { ActivityDetail } from '../types'

defineProps<{
  activity: ActivityDetail
  semesterName?: string | null
}>()

function dateRangeLabel(start: string, end: string): string {
  const s = formatCounselingDate(start)
  const e = formatCounselingDate(end)
  return start === end ? s : `${s} – ${e}`
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center gap-2">
      <Badge variant="outline">
        {{ ACTIVITY_CATEGORY_LABELS[activity.category] }}
      </Badge>
      <Badge :variant="ACTIVITY_STATUS_VARIANTS[activity.status]">
        {{ ACTIVITY_STATUS_LABELS[activity.status] }}
      </Badge>
      <Badge
        v-if="activity.academicYearLabel"
        variant="secondary"
      >
        TA {{ activity.academicYearLabel }}
      </Badge>
    </div>

    <dl
      class="grid gap-4 rounded-md border bg-muted/30 p-4 sm:grid-cols-2 lg:grid-cols-3"
    >
      <div>
        <dt class="text-xs text-muted-foreground">Tanggal Pelaksanaan</dt>
        <dd class="text-sm font-medium tabular-nums">
          {{ dateRangeLabel(activity.startDate, activity.endDate) }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Lokasi</dt>
        <dd class="text-sm font-medium">
          {{ activity.location || '-' }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Penanggung Jawab (PIC)</dt>
        <dd class="text-sm font-medium">
          {{ activity.picNameSnapshot ?? 'Belum ditentukan' }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Semester / Tahun Ajaran</dt>
        <dd class="text-sm font-medium">
          {{ semesterName || activity.academicYearLabel || '-' }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Perkiraan Peserta</dt>
        <dd class="text-sm font-medium tabular-nums">
          {{
            activity.participantCount !== null &&
            activity.participantCount !== undefined
              ? `${activity.participantCount} peserta`
              : '-'
          }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Ringkasan Arsip</dt>
        <dd class="text-sm font-medium tabular-nums">
          {{ activity.documentCount }} dokumen ·
          {{ activity.linkedLetterCount }} surat dispensasi
        </dd>
      </div>
      <div
        v-if="activity.summary"
        class="sm:col-span-2 lg:col-span-3"
      >
        <dt class="text-xs text-muted-foreground">Ringkasan Kegiatan</dt>
        <dd class="whitespace-pre-line text-sm">
          {{ activity.summary }}
        </dd>
      </div>
    </dl>
  </div>
</template>
