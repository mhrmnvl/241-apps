<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { FolderArchive } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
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
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { formatCounselingDate } from '@/shared/format'
import {
  ACTIVITY_CATEGORY_LABELS,
  ACTIVITY_STATUS_LABELS,
  ACTIVITY_STATUS_VARIANTS,
} from '@/shared/labels'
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

function onSemesterChange(value: AcceptableValue) {
  semesterId.value = typeof value === 'string' ? value : 'ALL'
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Beranda BK & Kesantrian</CardTitle>
        <Select
          :model-value="semesterId"
          @update:model-value="onSemesterChange"
        >
          <SelectTrigger
            aria-label="Filter semester"
            class="w-48"
          >
            <SelectValue placeholder="Pilih semester" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semester Aktif</SelectItem>
            <SelectItem
              v-for="sem in semesters"
              :key="sem.id"
              :value="sem.id"
            >
              {{ sem.name }}{{ sem.isActive ? ' (Aktif)' : '' }}
            </SelectItem>
          </SelectContent>
        </Select>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat ringkasan BK & Kesantrian</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data beranda.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
                      {{ formatCounselingDate(activity.startDate) }} -
                      {{ formatCounselingDate(activity.endDate) }}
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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
