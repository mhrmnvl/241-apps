<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Printer } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  ClassroomScopeFilterDialog,
  ClassroomScopeFilters,
} from '@/features/lookup/classroom'
import { buildLedgerColumns } from '../components/ledgerColumns'
import { useLedger } from '../composables/useLedger'

const ledger = useLedger()
const filterOpen = ref(false)

const columns = computed(() => buildLedgerColumns(ledger.subjects.value))
</script>

<template>
  <PageCard title="Legger Kelas">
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
      :data="ledger.rows.value"
      :is-loading="ledger.loading.value"
      :pinned-columns="{ left: ['no', 'name'] }"
      item-label="siswa"
      filter-column="name"
      filter-placeholder="Cari nama siswa"
      hide-pagination
    >
      <template #filters>
        <ClassroomScopeFilters
          v-model:semester-id="ledger.selectedSemesterId.value"
          v-model:grade-id="ledger.selectedGradeId.value"
          v-model:classroom-id="ledger.selectedClassroomId.value"
          :semesters="ledger.semesters.value"
          :grade-options="ledger.gradeOptions.value"
          :classrooms="ledger.classroomOptions.value"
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
        <DataTableEmpty :message="ledger.emptyMessage.value" />
      </template>
    </DataTable>

    <template #dialogs>
      <ClassroomScopeFilterDialog
        v-model:open="filterOpen"
        v-model:semester-id="ledger.selectedSemesterId.value"
        v-model:grade-id="ledger.selectedGradeId.value"
        v-model:classroom-id="ledger.selectedClassroomId.value"
        :semesters="ledger.semesters.value"
        :grade-options="ledger.gradeOptions.value"
        :classrooms="ledger.classroomOptions.value"
        without-all
      />
    </template>
  </PageCard>
</template>
