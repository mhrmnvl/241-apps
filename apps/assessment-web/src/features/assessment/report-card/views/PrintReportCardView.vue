<script setup lang="ts">
import { ref } from 'vue'
import { Filter, Printer } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  buildPrintReportCardColumns,
  CLASS_PRINT_ITEMS,
} from '../components/printReportCardColumns'
import { usePrintReportCard } from '../composables/usePrintReportCard'

const state = usePrintReportCard()
const filterOpen = ref(false)

const studentColumns = buildPrintReportCardColumns((enrollmentId, part) => {
  void state.printStudent(enrollmentId, part)
})
</script>

<template>
  <PageCard title="Cetak Rapor">
    <template #actions>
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
    </template>

    <ServiceUnavailable
      v-if="state.failure.isLoadingError.value"
      subject="Daftar siswa"
      message="Terjadi gangguan saat mengambil daftar siswa."
      :retry="state.failure.refetch"
      :is-retrying="state.failure.isFetching.value"
    />

    <DataTable
      v-else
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

    <template #dialogs>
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
    </template>
  </PageCard>
</template>
