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
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'
import { buildLeggerColumns } from '../components/leggerColumns'
import { useLegger } from '../composables/useLegger'

const legger = useLegger({ shared: true })
const search = ref('')
const filterOpen = ref(false)

const columns = computed(() => buildLeggerColumns(legger.subjects.value))

const filteredRows = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return legger.rows.value
  return legger.rows.value.filter((row) =>
    `${row.studentName ?? ''} ${row.studentNis ?? ''}`
      .toLowerCase()
      .includes(keyword),
  )
})

const emptyMessage = computed(() =>
  search.value.trim()
    ? 'Tidak ada siswa yang cocok dengan pencarian.'
    : legger.emptyMessage.value,
)

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Legger', href: '/class-teacher/my-ledger' },
])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Legger</CardTitle>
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
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="filteredRows"
          :is-loading="legger.loading.value"
          :pinned-columns="{ left: ['no', 'name'] }"
          item-label="siswa"
          hide-pagination
          :page-size="500"
        >
          <template
            v-if="legger.showFilters.value"
            #filters
          >
            <HomeroomScopeFilters />
          </template>
          <template #header-right>
            <SearchInput
              v-model="search"
              class="sm:w-48"
              label="Cari nama atau NIS"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              class="w-full"
              label="Cari nama atau NIS"
            />
          </template>
          <template
            v-if="legger.showFilters.value"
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
            <DataTableEmpty :message="emptyMessage" />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <HomeroomScopeFilterDialog
      v-if="legger.showFilters.value"
      v-model:open="filterOpen"
    />
  </div>
</template>
