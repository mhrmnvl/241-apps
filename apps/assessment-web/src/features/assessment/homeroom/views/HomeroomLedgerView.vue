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
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'
import { buildLedgerColumns } from '../components/ledgerColumns'
import { useLedger } from '../composables/useLedger'

const ledger = useLedger({ shared: true })
const search = ref('')
const filterOpen = ref(false)

const columns = computed(() => buildLedgerColumns(ledger.subjects.value))

const filteredRows = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return ledger.rows.value
  return ledger.rows.value.filter((row) =>
    `${row.studentName ?? ''} ${row.studentNis ?? ''}`
      .toLowerCase()
      .includes(keyword),
  )
})

const emptyMessage = computed(() =>
  search.value.trim()
    ? 'Tidak ada siswa yang cocok dengan pencarian.'
    : ledger.emptyMessage.value,
)

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Legger', href: '/class-teacher/my-ledger' },
])
</script>

<template>
  <PageCard title="Legger">
    <template #actions>
      <Button
        class="shrink-0"
        :disabled="ledger.rows.value.length === 0 || ledger.printing.value"
        @click="ledger.print"
      >
        <Printer />
        Cetak
      </Button>
    </template>

    <ServiceUnavailable
      v-if="ledger.failure.isLoadingError.value"
      subject="Legger"
      message="Terjadi gangguan saat mengambil legger."
      :retry="ledger.failure.refetch"
      :is-retrying="ledger.failure.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredRows"
      :is-loading="ledger.loading.value"
      :pinned-columns="{ left: ['no', 'name'] }"
      item-label="siswa"
      hide-pagination
    >
      <template
        v-if="ledger.showFilters.value"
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
        v-if="ledger.showFilters.value"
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

    <template #dialogs>
      <HomeroomScopeFilterDialog
        v-if="ledger.showFilters.value"
        v-model:open="filterOpen"
      />
    </template>
  </PageCard>
</template>
