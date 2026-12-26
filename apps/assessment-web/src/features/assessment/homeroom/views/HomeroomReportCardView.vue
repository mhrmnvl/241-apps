<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Printer } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  buildPrintReportCardColumns,
  CLASS_PRINT_ITEMS,
} from '@/features/assessment/report-card/components/printReportCardColumns'
import { usePrintReportCard } from '@/features/assessment/report-card/composables/usePrintReportCard'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'

const state = usePrintReportCard({ shared: true })
const search = ref('')
const filterOpen = ref(false)

const filteredRows = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return state.studentRows.value
  return state.studentRows.value.filter((row) =>
    `${row.studentName ?? ''} ${row.studentNis ?? ''} ${row.studentNisn ?? ''}`
      .toLowerCase()
      .includes(keyword),
  )
})

const studentColumns = buildPrintReportCardColumns((enrollmentId, part) => {
  void state.printStudent(enrollmentId, part)
})

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Rapor Siswa', href: '/class-teacher/report-card' },
])
</script>

<template>
  <PageCard title="Rapor Siswa">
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
      subject="Daftar rapor"
      message="Terjadi gangguan saat mengambil daftar rapor."
      :retry="state.failure.refetch"
      :is-retrying="state.failure.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="studentColumns"
      :data="filteredRows"
      :is-loading="state.loading.value"
      item-label="siswa"
      hide-pagination
    >
      <template
        v-if="state.showFilters.value"
        #filters
      >
        <HomeroomScopeFilters />
      </template>
      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-48"
          label="Cari nama, NIS, NISN"
        />
      </template>
      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          class="w-full"
          label="Cari nama, NIS, NISN"
        />
      </template>
      <template
        v-if="state.showFilters.value"
        #mobile-filter
      >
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
        <DataTableEmpty
          :message="
            !state.classroomId.value
              ? 'Pilih tingkat dan kelas terlebih dahulu.'
              : search.trim()
                ? 'Tidak ada siswa yang cocok dengan pencarian.'
                : state.emptyMessage.value
          "
        />
      </template>
    </DataTable>

    <template #dialogs>
      <HomeroomScopeFilterDialog
        v-if="state.showFilters.value"
        v-model:open="filterOpen"
      />
    </template>
  </PageCard>
</template>
