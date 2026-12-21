<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Hash } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import ParticipantNumberFilterDialog from '../components/ParticipantNumberFilterDialog.vue'
import ParticipantNumberFilterFields from '../components/ParticipantNumberFilterFields.vue'
import { participantNumberColumns } from '../components/participantNumberColumns'
import { useParticipantNumbers } from '../composables/useParticipantNumbers'

const state = useParticipantNumbers()
const filterOpen = ref(false)
const activeFiltersCount = computed(
  () =>
    (state.grade.value !== 'ALL' ? 1 : 0) +
    (state.classroom.value !== 'ALL' ? 1 : 0),
)
function resetFilters() {
  state.grade.value = 'ALL'
  state.classroom.value = 'ALL'
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Nomor Peserta</CardTitle>
        <Button
          class="shrink-0"
          :disabled="!state.semesterId.value || state.issuing.value"
          @click="state.issue"
        >
          <Hash class="size-4" />
          {{ state.issuing.value ? 'Menerbitkan...' : 'Terbitkan nomor' }}
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Card
          gap="none"
          class="shrink-0"
        >
          <CardHeader standard>
            <CardTitle size="md">Ringkasan Peserta</CardTitle>
          </CardHeader>
          <CardContent variant="standard">
            <dl class="grid gap-4 sm:grid-cols-3">
              <div>
                <dt class="text-[var(--text-label)] text-muted-foreground">
                  Terdaftar
                </dt>
                <dd class="mt-0.5 font-medium tabular-nums">
                  {{ state.rows.value.length }}
                </dd>
              </div>
              <div>
                <dt class="text-[var(--text-label)] text-muted-foreground">
                  Sudah bernomor
                </dt>
                <dd class="mt-0.5 font-medium tabular-nums">
                  {{ state.issuedCount.value }}
                </dd>
              </div>
              <div>
                <dt class="text-[var(--text-label)] text-muted-foreground">
                  Belum bernomor
                </dt>
                <dd
                  :class="[
                    'mt-0.5 font-medium tabular-nums',
                    state.rows.value.length - state.issuedCount.value > 0 &&
                      'text-warning',
                  ]"
                >
                  {{ state.rows.value.length - state.issuedCount.value }}
                </dd>
              </div>
            </dl>
          </CardContent>
        </Card>
        <Alert
          v-if="state.lastIssue.value && state.skippedNames.value.length"
          variant="destructive"
          class="shrink-0"
        >
          <AlertTitle>
            {{ state.skippedNames.value.length }} siswa dilewati karena belum
            memiliki tingkat kelas
          </AlertTitle>
          <AlertDescription>{{
            state.skippedNames.value.join(', ')
          }}</AlertDescription>
        </Alert>
        <Card
          gap="none"
          class="shrink-0"
        >
          <CardHeader standard>
            <CardTitle size="md">Daftar Siswa</CardTitle>
          </CardHeader>
          <CardContent variant="standard">
            <DataTable
              mobile="cards"
              :columns="participantNumberColumns"
              :data="state.filteredRows.value"
              :page="state.page.value"
              :page-size="state.pageSize.value"
              :hide-pagination="state.filteredRows.value.length <= 50"
              :is-loading="state.loading.value"
              item-label="siswa"
              @update:page="state.page.value = $event"
              @update:page-size="state.changePageSize"
            >
              <template #filters>
                <ParticipantNumberFilterFields
                  v-model:semester-id="state.semesterId.value"
                  v-model:grade="state.grade.value"
                  v-model:classroom="state.classroom.value"
                  :grade-options="state.gradeOptions.value"
                  :classroom-options="state.classroomOptions.value"
                />
              </template>
              <template #header-right>
                <SearchInput
                  v-model="state.search.value"
                  class="sm:w-48"
                  label="Cari nama atau NIS"
                />
              </template>
              <template #mobile-toolbar>
                <SearchInput
                  v-model="state.search.value"
                  label="Cari nama atau NIS"
                  class="w-full"
                />
              </template>
              <template #mobile-filter>
                <Button
                  variant="outline"
                  class="relative shrink-0"
                  @click="filterOpen = true"
                >
                  <Filter class="size-4" />
                  Filter
                  <span
                    v-if="activeFiltersCount"
                    class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
                  >
                    {{ activeFiltersCount }}
                  </span>
                </Button>
              </template>
              <template #empty>
                <DataTableEmpty
                  :message="
                    state.hasActiveFilter.value
                      ? 'Tidak ada siswa yang cocok dengan filter.'
                      : 'Belum ada siswa terdaftar pada semester ini.'
                  "
                />
              </template>
            </DataTable>
          </CardContent>
        </Card>
      </CardContent>
      <CardFooter plain />
    </Card>
    <ParticipantNumberFilterDialog
      v-if="filterOpen"
      v-model:semester-id="state.semesterId.value"
      v-model:grade="state.grade.value"
      v-model:classroom="state.classroom.value"
      :open="true"
      :grade-options="state.gradeOptions.value"
      :classroom-options="state.classroomOptions.value"
      :active-filters-count="activeFiltersCount"
      @update:open="(value: boolean) => !value && (filterOpen = false)"
      @reset="resetFilters"
    />
  </div>
</template>
