<script setup lang="ts">
import { PageCard, SelectFilter, ServiceUnavailable } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { RouterLink } from 'vue-router'
import { FolderArchive } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import {
  ACTIVITY_CATEGORY_LABELS,
  ACTIVITY_STATUS_LABELS,
  ACTIVITY_STATUS_VARIANTS,
} from '@/shared/labels'
import { semesterFilterOptions } from '@/features/counseling/references/semesterFilterOptions'
import AttentionStudentsTable from '../components/AttentionStudentsTable.vue'
import DashboardKpiCards from '../components/DashboardKpiCards.vue'
import { useDashboard } from '../composables/useDashboard'

const {
  semesterId,
  semesters,
  summary,
  attentionStudents,
  recentActivities,
  isPending,
  isError,
  refetch,
} = useDashboard()
</script>

<template>
  <PageCard title="Beranda BK & Kesantrian">
    <template #actions>
      <SelectFilter
        v-model="semesterId"
        label="Semester"
        :options="semesterFilterOptions(semesters, 'Semester aktif')"
      />
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Ringkasan BK & Kesantrian"
      message="Terjadi kesalahan saat mengambil data beranda."
      :retry="() => void refetch()"
    />

    <template v-else>
      <DashboardKpiCards
        :summary="summary"
        :is-pending="isPending"
      />

      <AttentionStudentsTable
        :students="attentionStudents"
        :is-loading="isPending"
      />

      <Card
        gap="none"
        class="shadow-none"
      >
        <CardHeader standard>
          <CardTitle size="md">Kegiatan Terbaru</CardTitle>
        </CardHeader>
        <CardContent variant="standard">
          <Empty v-if="!isPending && recentActivities.length === 0">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <FolderArchive aria-hidden="true" />
              </EmptyMedia>
              <EmptyTitle>Belum ada kegiatan</EmptyTitle>
              <EmptyDescription>
                Arsip kegiatan kesantrian terbaru akan tampil di sini.
              </EmptyDescription>
            </EmptyHeader>
          </Empty>

          <div
            v-else
            class="space-y-2"
          >
            <RouterLink
              v-for="activity in recentActivities"
              :key="activity.id"
              :to="`/activities/${activity.id}`"
              class="flex flex-wrap items-center justify-between gap-3 rounded-md border p-3 transition-colors hover:bg-muted/30"
            >
              <div class="min-w-0 space-y-0.5">
                <p class="truncate text-sm font-medium">
                  {{ activity.title }}
                </p>
                <p class="text-xs text-muted-foreground">
                  {{ ACTIVITY_CATEGORY_LABELS[activity.category] }} ·
                  {{ formatDate(activity.startDate) }} -
                  {{ formatDate(activity.endDate) }}
                  {{ activity.location ? `· ${activity.location}` : '' }}
                </p>
              </div>
              <Badge :variant="ACTIVITY_STATUS_VARIANTS[activity.status]">
                {{ ACTIVITY_STATUS_LABELS[activity.status] }}
              </Badge>
            </RouterLink>
          </div>
        </CardContent>
      </Card>
    </template>
  </PageCard>
</template>
