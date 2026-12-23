<script setup lang="ts">
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  ETHICS_SEVERITY_LABELS,
  ETHICS_SEVERITY_VARIANTS,
  INCIDENT_KIND_LABELS,
  INCIDENT_KIND_VARIANTS,
  INCIDENT_STATUS_LABELS,
  INCIDENT_STATUS_VARIANTS,
} from '@/shared/labels'
import type { IncidentDetail } from '../types'

defineProps<{
  incident: IncidentDetail
}>()
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center gap-2">
      <Badge :variant="INCIDENT_KIND_VARIANTS[incident.kind]">
        {{ INCIDENT_KIND_LABELS[incident.kind] }}
      </Badge>
      <Badge :variant="ETHICS_SEVERITY_VARIANTS[incident.severity]">
        {{ ETHICS_SEVERITY_LABELS[incident.severity] }}
      </Badge>
      <Badge :variant="INCIDENT_STATUS_VARIANTS[incident.status]">
        {{ INCIDENT_STATUS_LABELS[incident.status] }}
      </Badge>
    </div>

    <dl
      class="grid gap-4 rounded-md border bg-muted/30 p-4 sm:grid-cols-2 lg:grid-cols-3"
    >
      <div>
        <dt class="text-xs text-muted-foreground">Santri</dt>
        <dd class="text-sm font-medium">
          <RouterLink
            :to="`/students/${incident.studentId}`"
            class="text-primary hover:underline"
          >
            {{ incident.studentNameSnapshot }}
          </RouterLink>
          <span class="block text-xs text-muted-foreground tabular-nums">
            NIS {{ incident.studentNisSnapshot ?? '-' }} ·
            {{ incident.classroomNameSnapshot ?? '-' }}
          </span>
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Tanggal &amp; Jam</dt>
        <dd class="text-sm font-medium tabular-nums">
          {{ formatDate(incident.occurredOn) }}
          {{
            incident.occurredTime
              ? `· ${formatTime(incident.occurredTime)} WIB`
              : ''
          }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Poin Pelanggaran</dt>
        <dd class="text-sm font-semibold tabular-nums">
          {{ incident.points }} poin
        </dd>
      </div>
      <div v-if="incident.ethicsRuleCode">
        <dt class="text-xs text-muted-foreground">Pasal Kode Etik</dt>
        <dd class="text-sm font-medium">
          {{ incident.ethicsRuleCode }} · {{ incident.ethicsRuleTitle }}
        </dd>
      </div>
      <div v-if="incident.location">
        <dt class="text-xs text-muted-foreground">Lokasi</dt>
        <dd class="text-sm font-medium">{{ incident.location }}</dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Dicatat Oleh</dt>
        <dd class="text-sm font-medium">
          {{ incident.recordedByName ?? '-' }}
        </dd>
      </div>
      <div class="sm:col-span-2 lg:col-span-3">
        <dt class="text-xs text-muted-foreground">Ringkasan</dt>
        <dd class="text-sm font-medium">{{ incident.summary }}</dd>
      </div>
      <div
        v-if="incident.chronology"
        class="sm:col-span-2 lg:col-span-3"
      >
        <dt class="text-xs text-muted-foreground">Kronologi</dt>
        <dd class="whitespace-pre-line text-sm">
          {{ incident.chronology }}
        </dd>
      </div>
      <div
        v-if="incident.actionTaken"
        class="sm:col-span-2 lg:col-span-3"
      >
        <dt class="text-xs text-muted-foreground">Tindakan Awal</dt>
        <dd class="whitespace-pre-line text-sm">
          {{ incident.actionTaken }}
        </dd>
      </div>
    </dl>
  </div>
</template>
