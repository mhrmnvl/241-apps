<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Printer } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  ClassroomScopeFilterDialog,
  ClassroomScopeFilters,
} from '@/features/lookup/classroom'
import { buildLeggerColumns } from '../components/leggerColumns'
import { useLegger } from '../composables/useLegger'

const legger = useLegger()
const filterOpen = ref(false)

const columns = computed(() => buildLeggerColumns(legger.subjects.value))
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Legger Kelas</CardTitle>
        <Button
          class="shrink-0"
          :disabled="legger.rows.value.length === 0 || legger.printing.value"
          @click="legger.print"
        >
          <Printer />
          Cetak
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="legger.rows.value"
          :is-loading="legger.loading.value"
          :pinned-columns="{ left: ['no', 'name'] }"
          item-label="siswa"
          filter-column="name"
          filter-placeholder="Cari nama siswa"
          hide-pagination
        >
          <template #filters>
            <ClassroomScopeFilters
              v-model:semester-id="legger.selectedSemesterId.value"
              v-model:grade-id="legger.selectedGradeId.value"
              v-model:classroom-id="legger.selectedClassroomId.value"
              :semesters="legger.semesters.value"
              :grade-options="legger.gradeOptions.value"
              :classrooms="legger.classroomOptions.value"
              without-all
            />
          </template>
          <template #mobile-filter>
            <Button
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              <Filter />
              Filter
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty :message="legger.emptyMessage.value" />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ClassroomScopeFilterDialog
      v-model:open="filterOpen"
      v-model:semester-id="legger.selectedSemesterId.value"
      v-model:grade-id="legger.selectedGradeId.value"
      v-model:classroom-id="legger.selectedClassroomId.value"
      :semesters="legger.semesters.value"
      :grade-options="legger.gradeOptions.value"
      :classrooms="legger.classroomOptions.value"
      without-all
    />
  </div>
</template>
