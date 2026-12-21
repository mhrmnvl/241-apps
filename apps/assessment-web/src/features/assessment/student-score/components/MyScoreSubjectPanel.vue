<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ClipboardList, FileCheck2 } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { useSemestersQuery } from '@/features/lookup/semester'
import {
  myScoreAsasColumns,
  myScoreSumatifColumns,
  type MyScoreSubjectGroup,
} from './myScoreColumns'

const props = defineProps<{ subject: MyScoreSubjectGroup }>()
const { can } = useRoleGuard()
const activeTab = ref<'sumatif' | 'asas'>('sumatif')

const semestersQuery = useSemestersQuery({
  enabled: computed(() => can('semesters.read')),
})

const semester = computed(
  () =>
    semestersQuery.data.value?.find((s) => s.id === props.subject.semesterId) ??
    null,
)
const academicYearName = computed(
  () => semester.value?.academicYear?.name ?? '-',
)
const semesterName = computed(() => {
  const raw = semester.value?.type?.name?.trim()
  if (!raw) return '-'
  if (raw.toUpperCase() === 'ODD') return 'Ganjil'
  if (raw.toUpperCase() === 'EVEN') return 'Genap'
  return raw
})

watch(
  () => props.subject.key,
  () => {
    activeTab.value = 'sumatif'
  },
)
</script>

<template>
  <div class="space-y-4">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Rincian Mata Pelajaran</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <dl class="grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Tahun Ajaran
            </dt>
            <dd class="mt-0.5">{{ academicYearName }}</dd>
          </div>
          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Semester
            </dt>
            <dd class="mt-0.5">{{ semesterName }}</dd>
          </div>
          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Kelas
            </dt>
            <dd class="mt-0.5">{{ subject.classroomCode }}</dd>
          </div>
          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Guru Pengampu
            </dt>
            <dd class="mt-0.5 truncate">{{ subject.teacherName }}</dd>
          </div>
          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">KKTP</dt>
            <dd class="mt-0.5 tabular-nums">
              {{ subject.passingScore ?? '-' }}
            </dd>
          </div>
        </dl>
      </CardContent>
    </Card>

    <Card gap="none">
      <Tabs v-model="activeTab">
        <CardHeader standard>
          <TabsList>
            <TabsTrigger value="sumatif">
              <ClipboardList />
              Sumatif
            </TabsTrigger>
            <TabsTrigger value="asas">
              <FileCheck2 />
              ASAS
            </TabsTrigger>
          </TabsList>
        </CardHeader>

        <CardContent variant="standard">
          <TabsContent
            value="sumatif"
            class="mt-0"
          >
            <DataTable
              mobile="cards"
              :columns="myScoreSumatifColumns"
              :data="subject.sumatif"
              item-label="penilaian"
              hide-pagination
              :page-size="500"
            >
              <template #empty>
                <DataTableEmpty message="Belum ada penilaian sumatif." />
              </template>
            </DataTable>
          </TabsContent>

          <TabsContent
            value="asas"
            class="mt-0"
          >
            <DataTable
              mobile="cards"
              :columns="myScoreAsasColumns"
              :data="subject.asas"
              item-label="penilaian"
              hide-pagination
              :page-size="500"
            >
              <template #empty>
                <DataTableEmpty message="Belum ada penilaian ASAS." />
              </template>
            </DataTable>
          </TabsContent>
        </CardContent>
      </Tabs>
    </Card>
  </div>
</template>
