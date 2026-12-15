<script setup lang="ts">
import { ref } from 'vue'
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
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'
import {
  ClassroomScopeFilterDialog,
  ClassroomScopeFilters,
} from '@/features/lookup/classroom'
import {
  buildPrintRaporColumns,
  CLASS_PRINT_ITEMS,
} from '../components/printRaporColumns'
import { usePrintRapor } from '../composables/usePrintRapor'

const state = usePrintRapor()
const filterOpen = ref(false)

const studentColumns = buildPrintRaporColumns((enrollmentId, part) => {
  void state.printStudent(enrollmentId, part)
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Cetak Rapor</CardTitle>
        <DropdownMenu>
          <DropdownMenuTrigger as-child>
            <Button
              class="shrink-0"
              :disabled="
                !state.classroomId.value ||
                state.studentRows.value.length === 0 ||
                state.printing.value
              "
            >
              <Printer />
              Cetak
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem
              v-for="item in CLASS_PRINT_ITEMS"
              :key="item.part"
              @click="state.printClass(item.part)"
            >
              <Printer class="mr-2 size-4 text-muted-foreground" />
              {{ item.label }}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="studentColumns"
          :data="state.studentRows.value"
          :is-loading="state.loading.value"
          item-label="siswa"
          filter-column="name"
          filter-placeholder="Cari nama siswa"
          hide-pagination
        >
          <template #filters>
            <ClassroomScopeFilters
              v-model:semester-id="state.selectedSemesterId.value"
              v-model:grade-id="state.selectedGradeId.value"
              v-model:classroom-id="state.selectedClassroomId.value"
              :semesters="state.semesters.value"
              :grade-options="state.gradeOptions.value"
              :classrooms="state.classroomOptions.value"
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
            <DataTableEmpty :message="state.emptyMessage.value" />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ClassroomScopeFilterDialog
      v-model:open="filterOpen"
      v-model:semester-id="state.selectedSemesterId.value"
      v-model:grade-id="state.selectedGradeId.value"
      v-model:classroom-id="state.selectedClassroomId.value"
      :semesters="state.semesters.value"
      :grade-options="state.gradeOptions.value"
      :classrooms="state.classroomOptions.value"
      without-all
    />
  </div>
</template>
