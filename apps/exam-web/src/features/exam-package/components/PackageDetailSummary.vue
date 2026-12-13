<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  packageStatusLabel,
  statusVariant,
  type ExamPackageView,
} from '../types'

defineProps<{
  pkg: ExamPackageView
  subjectName: string
  gradeName: string
  totalPoints: number
  updatedLabel: string | null
}>()
</script>

<template>
  <dl
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2 text-control"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-muted-foreground">Status</dt>
      <dd>
        <Badge :variant="statusVariant(pkg.status)">
          {{ packageStatusLabel(pkg.status) }}
        </Badge>
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-muted-foreground">Mata Pelajaran</dt>
      <dd class="font-medium">{{ subjectName }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-muted-foreground">Tingkat</dt>
      <dd class="font-medium">{{ gradeName }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-muted-foreground">Soal</dt>
      <dd class="font-medium">{{ pkg.items.length }}</dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-muted-foreground">Poin</dt>
      <dd class="font-medium">{{ totalPoints }}</dd>
    </div>
    <div
      v-if="updatedLabel"
      class="flex flex-col gap-0.5"
    >
      <dt class="text-muted-foreground">Diperbarui</dt>
      <dd class="font-medium">{{ updatedLabel }}</dd>
    </div>
  </dl>
</template>
