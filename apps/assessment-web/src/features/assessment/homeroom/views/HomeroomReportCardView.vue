<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Printer } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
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
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  buildPrintRaporColumns,
  CLASS_PRINT_ITEMS,
} from '@/features/assessment/rapor/components/printRaporColumns'
import { usePrintRapor } from '@/features/assessment/rapor/composables/usePrintRapor'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'

const state = usePrintRapor({ shared: true })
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

const studentColumns = buildPrintRaporColumns((enrollmentId, part) => {
  void state.printStudent(enrollmentId, part)
})

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Rapor Siswa', href: '/class-teacher/report-card' },
])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Rapor Siswa</CardTitle>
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
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="studentColumns"
          :data="filteredRows"
          :is-loading="state.loading.value"
          item-label="siswa"
          hide-pagination
          :page-size="500"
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
      </CardContent>
      <CardFooter plain />
    </Card>

    <HomeroomScopeFilterDialog
      v-if="state.showFilters.value"
      v-model:open="filterOpen"
    />
  </div>
</template>
