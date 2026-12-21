<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { AlertCircle, BookOpen, HeartHandshake, Trophy } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import { raporApi } from '../api/raporApi'
import { raporKeys } from '../queryKeys'
import type { ReportCardDto } from '../types'
import MyRaporActivitiesTab from './MyRaporActivitiesTab.vue'
import { myRaporDetailColumns } from './myRaporDetailColumns'
import { myRaporPersonalityColumns } from './myRaporExtraColumns'
import {
  academicYearText,
  classroomText,
  formatAverage,
  semesterTermText,
} from './raporColumns'

const props = defineProps<{ rapor: ReportCardDto }>()
const activeTab = ref<'subjects' | 'personality' | 'activities'>('subjects')

watch(
  () => props.rapor.id,
  () => {
    activeTab.value = 'subjects'
  },
)

const detailQuery = useQuery({
  queryKey: computed(() => raporKeys.detail(props.rapor.id, 'own')),
  queryFn: () => raporApi.getMyRaporDetail(props.rapor.id),
})

const detail = computed(() => detailQuery.data.value ?? null)
const rankText = computed(() => {
  const rank = detail.value?.rank
  if (rank === null || rank === undefined) return '-'
  const size = detail.value?.classSize
  return size ? `${rank} dari ${size}` : String(rank)
})
const errorMessage = computed(() =>
  detailQuery.error.value
    ? assessmentErrorMessage(
        detailQuery.error.value,
        'Gagal memuat rincian rapor.',
      )
    : null,
)
</script>

<template>
  <div class="space-y-4">
    <template v-if="detailQuery.isPending.value">
      <Skeleton class="h-36 w-full rounded-lg" />
      <Skeleton class="h-64 w-full rounded-lg" />
    </template>

    <Alert
      v-else-if="errorMessage"
      variant="destructive"
    >
      <AlertCircle />
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>

    <template v-else-if="detail">
      <Card gap="none">
        <CardHeader standard>
          <CardTitle size="md">Ringkasan Rapor</CardTitle>
        </CardHeader>
        <CardContent variant="standard">
          <dl class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <div>
              <dt class="text-control text-muted-foreground">Tahun Ajaran</dt>
              <dd class="mt-0.5 font-medium">{{ academicYearText(detail) }}</dd>
            </div>
            <div>
              <dt class="text-control text-muted-foreground">Semester</dt>
              <dd class="mt-0.5 font-medium">{{ semesterTermText(detail) }}</dd>
            </div>
            <div>
              <dt class="text-control text-muted-foreground">Kelas</dt>
              <dd class="mt-0.5 font-medium">{{ classroomText(detail) }}</dd>
            </div>
            <div>
              <dt class="text-control text-muted-foreground">Rata-rata</dt>
              <dd class="mt-0.5 font-medium tabular-nums">
                {{ formatAverage(detail) }}
              </dd>
            </div>
            <div>
              <dt class="text-control text-muted-foreground">Peringkat</dt>
              <dd class="mt-0.5 font-medium tabular-nums">{{ rankText }}</dd>
            </div>
            <div>
              <dt class="text-control text-muted-foreground">Sakit</dt>
              <dd class="mt-0.5 font-medium text-warning tabular-nums">
                {{ detail.attendance.SICK }}
              </dd>
            </div>
            <div>
              <dt class="text-control text-muted-foreground">Izin</dt>
              <dd class="mt-0.5 font-medium text-info tabular-nums">
                {{ detail.attendance.EXCUSED }}
              </dd>
            </div>
            <div>
              <dt class="text-control text-muted-foreground">Alpha</dt>
              <dd class="mt-0.5 font-medium text-destructive tabular-nums">
                {{ detail.attendance.ABSENT }}
              </dd>
            </div>
            <div
              v-if="detail.promotion?.trim()"
              class="col-span-full"
            >
              <dt class="text-control text-muted-foreground">Keterangan</dt>
              <dd class="mt-0.5 font-medium">{{ detail.promotion.trim() }}</dd>
            </div>
            <div
              v-if="detail.employeeNote?.trim()"
              class="col-span-full"
            >
              <dt class="text-control text-muted-foreground">
                Catatan Wali Kelas
              </dt>
              <dd class="mt-0.5 whitespace-pre-wrap">
                {{ detail.employeeNote.trim() }}
              </dd>
            </div>
          </dl>
        </CardContent>
      </Card>

      <Card gap="none">
        <Tabs v-model="activeTab">
          <CardHeader standard>
            <TabsList>
              <TabsTrigger value="subjects">
                <BookOpen />
                Nilai Mapel
              </TabsTrigger>
              <TabsTrigger value="personality">
                <HeartHandshake />
                Sikap
              </TabsTrigger>
              <TabsTrigger value="activities">
                <Trophy />
                Kegiatan & Prestasi
              </TabsTrigger>
            </TabsList>
          </CardHeader>

          <CardContent variant="standard">
            <TabsContent
              value="subjects"
              class="mt-0"
            >
              <DataTable
                mobile="cards"
                :columns="myRaporDetailColumns"
                :data="detail.subjects"
                item-label="mata pelajaran"
                hide-pagination
                :page-size="500"
              >
                <template #empty>
                  <DataTableEmpty message="Belum ada nilai mata pelajaran." />
                </template>
              </DataTable>
            </TabsContent>

            <TabsContent
              value="personality"
              class="mt-0"
            >
              <DataTable
                mobile="cards"
                :columns="myRaporPersonalityColumns"
                :data="detail.personality ?? []"
                item-label="sikap"
                hide-pagination
                :page-size="500"
              >
                <template #empty>
                  <DataTableEmpty message="Belum ada data sikap." />
                </template>
              </DataTable>
            </TabsContent>

            <TabsContent
              value="activities"
              class="mt-0"
            >
              <MyRaporActivitiesTab
                :extracurriculars="detail.extracurriculars ?? []"
                :cocurriculars="detail.cocurriculars ?? []"
                :cocurricular-note="detail.cocurricularNote"
                :achievements="detail.achievements ?? []"
              />
            </TabsContent>
          </CardContent>
        </Tabs>
      </Card>
    </template>
  </div>
</template>
