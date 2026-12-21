<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { ChevronRight, FileText } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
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
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  academicYearText,
  classroomText,
  formatAverage,
  semesterTermText,
} from '@/features/assessment/rapor/components/raporColumns'
import type { ReportCardDto } from '@/features/assessment/rapor/types'

const props = defineProps<{
  rapor: ReportCardDto | null
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canOpenOwnReportCard = computed(() => can('report-cards.read-own'))

const totalScore = computed(() => {
  const subjects = props.rapor?.subjects ?? []
  if (subjects.length === 0) return '-'
  return String(
    Math.round(subjects.reduce((sum, s) => sum + Number(s.score), 0)),
  )
})
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Rapor Terbaru</CardTitle>
      <Button
        v-if="canOpenOwnReportCard"
        as-child
        variant="ghost"
        size="sm"
      >
        <RouterLink :to="{ name: 'my-rapor' }">
          Lihat Semua
          <ChevronRight />
        </RouterLink>
      </Button>
    </CardHeader>

    <CardContent variant="standard">
      <div
        v-if="loading"
        class="grid grid-cols-2 gap-4"
      >
        <Skeleton
          v-for="i in 4"
          :key="i"
          class="h-10 w-full rounded-md"
        />
      </div>

      <Empty v-else-if="!rapor">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <FileText class="size-4" />
          </EmptyMedia>
          <EmptyTitle>Belum ada rapor yang diterbitkan.</EmptyTitle>
        </EmptyHeader>
      </Empty>

      <dl
        v-else
        class="grid grid-cols-2 gap-4"
      >
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Tahun Ajaran
          </dt>
          <dd class="mt-0.5">{{ academicYearText(rapor) }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Semester
          </dt>
          <dd class="mt-0.5">{{ semesterTermText(rapor) }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">Kelas</dt>
          <dd class="mt-0.5">{{ classroomText(rapor) }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Jumlah Nilai
          </dt>
          <dd class="mt-0.5 tabular-nums">{{ totalScore }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Rata-rata
          </dt>
          <dd class="mt-0.5 tabular-nums">{{ formatAverage(rapor) }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Peringkat
          </dt>
          <dd class="mt-0.5 tabular-nums">{{ rapor.rank ?? '-' }}</dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
