<script setup lang="ts">
import { ActionTrail } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
}>()
</script>

<template>
  <Card
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <CardTitle size="md">Detail Paket Soal</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <dl class="grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">Status</dt>
          <dd class="mt-0.5">
            <Badge :variant="statusVariant(pkg.status)">
              {{ packageStatusLabel(pkg.status) }}
            </Badge>
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Mata Pelajaran
          </dt>
          <dd class="mt-0.5 truncate">{{ subjectName }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Tingkat
          </dt>
          <dd class="mt-0.5">{{ gradeName }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">Soal</dt>
          <dd class="mt-0.5 tabular-nums">{{ pkg.items.length }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">Poin</dt>
          <dd class="mt-0.5 tabular-nums">{{ totalPoints }}</dd>
        </div>
      </dl>
      <ActionTrail
        class="mt-3"
        :actions="[['Disusun', pkg.createdByName, pkg.createdAt]]"
      />
    </CardContent>
  </Card>
</template>
