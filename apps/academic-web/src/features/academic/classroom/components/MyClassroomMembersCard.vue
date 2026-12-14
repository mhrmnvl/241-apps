<script setup lang="ts">
import { Users } from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import type { ClassroomEnrollment } from '../types'
import { baseEnrollmentColumns } from './enrollmentColumns'

defineProps<{
  classmates: ClassroomEnrollment[]
}>()
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader plain>
      <div class="flex items-center gap-2">
        <CardTitle size="md">Teman Sekelas</CardTitle>
        <Badge variant="secondary">{{ classmates.length }}</Badge>
      </div>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <Empty v-if="classmates.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Users class="size-5" />
          </EmptyMedia>
          <EmptyTitle>Belum ada siswa terdaftar di kelas ini.</EmptyTitle>
        </EmptyHeader>
      </Empty>

      <DataTable
        v-else
        mobile="cards"
        :columns="baseEnrollmentColumns"
        :data="classmates"
        filter-column="name"
        filter-placeholder="Cari nama siswa..."
        item-label="siswa"
        hide-per-page
        hide-pagination
        :page-size="500"
      />
    </CardContent>
  </Card>
</template>
