<script setup lang="ts">
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { examTypeLabel } from '@/features/exam-shared/examType'
import { activityStatusLabel, type ExamActivityDetail } from '../types'
import {
  formatActivityClock,
  formatActivityDate,
} from './activityDetailColumns'
import DeliveryBadge from './DeliveryBadge.vue'

defineProps<{
  detail: ExamActivityDetail
  isOffline: boolean
}>()
</script>

<template>
  <dl
    class="flex shrink-0 flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Jenis</dt>
      <dd class="font-medium">
        {{ detail.type ? examTypeLabel(detail.type) : '-' }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Mode</dt>
      <dd class="font-medium">
        <DeliveryBadge
          :delivery-mode="detail.deliveryMode"
          :offline-kind="detail.offlineKind ?? null"
        />
      </dd>
    </div>
    <div
      v-if="isOffline"
      class="flex flex-col gap-0.5"
    >
      <dt class="text-control text-muted-foreground">Nilai maksimal</dt>
      <dd class="font-medium">{{ detail.maxScore }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Tingkat</dt>
      <dd class="font-medium">{{ gradeText(detail.gradeName) }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Status</dt>
      <dd class="font-medium">{{ activityStatusLabel(detail.status) }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Tanggal Mulai</dt>
      <dd class="font-medium">{{ formatActivityDate(detail.startsAt) }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Tanggal Selesai</dt>
      <dd class="font-medium">{{ formatActivityDate(detail.endsAt) }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Jam</dt>
      <dd class="font-medium">
        {{ formatActivityClock(detail.startsAt) }} -
        {{ formatActivityClock(detail.endsAt) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Durasi</dt>
      <dd class="font-medium">{{ detail.durationMinutes }} menit</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Token</dt>
      <dd class="font-medium">
        {{ detail.tokenMode === 'ROTATING' ? 'Berputar' : 'Tetap' }}
      </dd>
    </div>
  </dl>
</template>
