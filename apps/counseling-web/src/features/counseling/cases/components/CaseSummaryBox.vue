<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatCounselingDate } from '@/shared/format'
import {
  CASE_CATEGORY_LABELS,
  CASE_SOURCE_LABELS,
  CASE_STATUS_LABELS,
  CASE_STATUS_VARIANTS,
} from '@/shared/labels'
import type { CaseDetail } from '../types'

defineProps<{
  caseDetail: CaseDetail
}>()
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center gap-2">
      <Badge variant="outline">
        {{ caseDetail.caseNumber }}
      </Badge>
      <Badge :variant="CASE_STATUS_VARIANTS[caseDetail.status]">
        {{ CASE_STATUS_LABELS[caseDetail.status] }}
      </Badge>
      <Badge variant="secondary">
        {{ CASE_CATEGORY_LABELS[caseDetail.category] }}
      </Badge>
    </div>

    <dl
      class="grid gap-4 rounded-md border bg-muted/30 p-4 sm:grid-cols-2 lg:grid-cols-3"
    >
      <div>
        <dt class="text-xs text-muted-foreground">Santri</dt>
        <dd class="text-sm font-medium">
          <RouterLink
            :to="`/students/${caseDetail.studentId}`"
            class="text-primary hover:underline"
          >
            {{ caseDetail.studentName }}
          </RouterLink>
          <span class="block text-xs text-muted-foreground tabular-nums">
            NIS {{ caseDetail.studentNis ?? '-' }} ·
            {{ caseDetail.classroomName ?? '-' }}
          </span>
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Sumber Rujukan</dt>
        <dd class="text-sm font-medium">
          {{ CASE_SOURCE_LABELS[caseDetail.source] }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Konselor Penanggung Jawab</dt>
        <dd class="text-sm font-medium">
          {{ caseDetail.assignedCounselorName ?? 'Belum ditentukan' }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Tanggal Buka</dt>
        <dd class="text-sm font-medium tabular-nums">
          {{ formatCounselingDate(caseDetail.openedOn) }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Tanggal Tutup</dt>
        <dd class="text-sm font-medium tabular-nums">
          {{ formatCounselingDate(caseDetail.closedOn) }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Ringkasan Tautan</dt>
        <dd class="text-sm font-medium tabular-nums">
          {{ caseDetail.incidentCount }} insiden ·
          {{ caseDetail.sessionCount }} sesi
        </dd>
      </div>
      <div class="sm:col-span-2 lg:col-span-3">
        <dt class="text-xs text-muted-foreground">Judul Kasus</dt>
        <dd class="text-sm font-semibold">{{ caseDetail.title }}</dd>
      </div>
      <div
        v-if="caseDetail.summary"
        class="sm:col-span-2 lg:col-span-3"
      >
        <dt class="text-xs text-muted-foreground">
          Ringkasan Umum (Non-Sensitif)
        </dt>
        <dd class="whitespace-pre-line text-sm">
          {{ caseDetail.summary }}
        </dd>
      </div>
    </dl>
  </div>
</template>
