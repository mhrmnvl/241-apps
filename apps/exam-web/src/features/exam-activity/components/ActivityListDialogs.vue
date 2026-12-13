<script setup lang="ts">
import type { ActivityStatus, ExamActivityRecord } from '../types'
import ActivityListFilterDialog from './ActivityListFilterDialog.vue'
import ActivityStatusDialog from './ActivityStatusDialog.vue'
import AttachPackageDialog from './AttachPackageDialog.vue'

defineProps<{
  filterOpen: boolean
  statusFilter: 'ALL' | ActivityStatus
  statusTarget: ExamActivityRecord | null
  statusPreset: ActivityStatus | undefined
  attachTarget: ExamActivityRecord | null
}>()

const emit = defineEmits<{
  'update:filterOpen': [value: boolean]
  'update:statusFilter': [value: 'ALL' | ActivityStatus]
  closeStatus: []
  closeAttach: []
  refresh: []
}>()
</script>

<template>
  <ActivityListFilterDialog
    :open="filterOpen"
    :status-filter="statusFilter"
    @update:open="emit('update:filterOpen', $event)"
    @update:status-filter="emit('update:statusFilter', $event)"
  />
  <ActivityStatusDialog
    :open="statusTarget !== null"
    :activity="statusTarget"
    :preset-status="statusPreset"
    @update:open="(value: boolean) => value || emit('closeStatus')"
    @saved="emit('refresh')"
  />
  <AttachPackageDialog
    :open="attachTarget !== null"
    :activity="attachTarget"
    @update:open="(value: boolean) => !value && emit('closeAttach')"
    @attached="emit('refresh')"
  />
</template>
