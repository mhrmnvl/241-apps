<script setup lang="ts">
import { Switch } from '@mts241alikhlash/ui/switch'
import type { ExamActivityDetail } from '../types'

defineProps<{
  detail: ExamActivityDetail
  isOffline: boolean
  canAttach: boolean
  canManage: boolean
  autoStatusSaving: boolean
  autoStatusError: string | null
}>()

const emit = defineEmits<{
  toggleAutoStatus: [next: boolean]
}>()
</script>

<template>
  <p
    v-if="isOffline"
    class="text-control text-muted-foreground"
  >
    Ujian offline tidak dibuka di aplikasi. Status hanya menandai jadwal
    terbagi, berlangsung, atau selesai.
  </p>
  <p
    v-if="canAttach && canManage && detail.status === 'DRAFT'"
    class="text-control text-muted-foreground"
  >
    Jadwal bisa dibagikan tanpa paket soal; ujian baru bisa dibuka setelah paket
    dipasang.
  </p>
  <p
    v-else-if="canAttach && canManage && detail.status === 'SCHEDULED'"
    class="text-control text-muted-foreground"
  >
    Jadwal sudah dibagikan tanpa paket soal; ujian baru bisa dibuka setelah
    paket dipasang.
  </p>
  <div class="shrink-0 space-y-1">
    <label class="flex items-center gap-2 text-control">
      <Switch
        :model-value="detail.autoStatus"
        :disabled="!canManage || autoStatusSaving"
        aria-label="Auto status"
        @update:model-value="emit('toggleAutoStatus', Boolean($event))"
      />
      <span>Auto status</span>
    </label>
    <p class="text-control text-muted-foreground">
      Dibuka {{ detail.policy.autoOpenLeadMinutes }} menit sebelum mulai dan
      ditutup {{ detail.policy.autoCloseGraceMinutes }} menit setelah selesai.
    </p>
    <p
      v-if="autoStatusError !== null"
      role="alert"
      class="text-control text-destructive"
    >
      {{ autoStatusError }}
    </p>
  </div>
</template>
