<script setup lang="ts">
import { computed, ref } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, FilterDialog } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import ClearanceFilters from '../components/ClearanceFilters.vue'
import { createClearanceColumns } from '../components/clearanceColumns'
import { useClearance } from '../composables/useClearance'

const {
  selectedSemesterId,
  selectedClassroomId,
  semesters,
  classrooms,
  report,
  students,
  isPending,
  isError,
  refetch,
} = useClearance()

const filterOpen = ref(false)
const columns = computed(() => createClearanceColumns())

function resetFilters() {
  const active = findActive(semesters.value)
  if (active) selectedSemesterId.value = active.id
  if (classrooms.value[0]) selectedClassroomId.value = classrooms.value[0].id
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Bebas Pustaka</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat laporan bebas pustaka</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Terjadi kesalahan saat mengambil data kelas atau semester.
            </span>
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
          <dl
            v-if="report"
            class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
          >
            <div class="flex flex-col gap-0.5">
              <dt class="text-xs text-muted-foreground">Total Siswa</dt>
              <dd class="text-sm font-medium tabular-nums">
                {{ report.totalStudents }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-xs text-muted-foreground">Bebas Pustaka</dt>
              <dd class="text-sm font-medium text-success tabular-nums">
                {{ report.clearCount }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-xs text-muted-foreground">Ada Tanggungan</dt>
              <dd class="text-sm font-medium text-destructive tabular-nums">
                {{ report.blockedCount }}
              </dd>
            </div>
          </dl>

          <DataTable
            mobile="cards"
            :columns="columns"
            :data="students"
            :is-loading="isPending"
            hide-pagination
            hide-per-page
            item-label="siswa"
          >
            <template #filters>
              <ClearanceFilters
                v-model:semester-id="selectedSemesterId"
                v-model:classroom-id="selectedClassroomId"
                :semesters="semesters"
                :classrooms="classrooms"
              />
            </template>

            <template #mobile-filter>
              <Button
                type="button"
                variant="outline"
                class="shrink-0"
                @click="filterOpen = true"
              >
                <Filter aria-hidden="true" />
                Filter
              </Button>
            </template>

            <template #empty>
              <DataTableEmpty
                message="Belum ada data siswa pada kelas terpilih."
              />
            </template>
          </DataTable>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <FilterDialog
      v-if="!isError"
      v-model:open="filterOpen"
      title="Pilih Semester & Kelas"
      description="Pilih semester dan kelas untuk laporan bebas pustaka."
      @reset="resetFilters"
    >
      <ClearanceFilters
        v-model:semester-id="selectedSemesterId"
        v-model:classroom-id="selectedClassroomId"
        :semesters="semesters"
        :classrooms="classrooms"
        full-width
      />
    </FilterDialog>
  </div>
</template>
