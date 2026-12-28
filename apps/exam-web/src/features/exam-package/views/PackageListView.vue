<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import { Plus } from '@lucide/vue'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  categoryOf,
  sectionPrefixOf,
  type ExamType,
} from '@/features/exam-shared/examType'
import PackageFilterFields from '../components/PackageFilterFields.vue'
import PackageListDialogs from '../components/PackageListDialogs.vue'
import { usePackageList } from '../composables/usePackageList'
import { usePackageListActions } from '../composables/usePackageListActions'
import { usePackageListScope } from '../composables/usePackageListScope'
import { useExamPackageStore } from '../stores/examPackageStore'
import { PACKAGE_STATUS_LABELS } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const store = useExamPackageStore()
const { subjectOptions, gradeOptions } = storeToRefs(store)

const {
  routeSubjectId,
  scopedBySubject,
  search,
  subjectId,
  gradeId,
  status,
  page,
  pageSize,
  subjectTitle,
  showBack,

  changePageSize,
} = usePackageListScope()

const { packages, totalItems, loading, listError, filtersPending, refresh } =
  usePackageList({ search, subjectId, gradeId, status }, page, pageSize)

const {
  createOpen,
  historyTarget,
  renameTarget,
  scheduleTarget,
  submitTarget,
  submitting,
  submitError,
  columns,
  openPackage,
  confirmSubmit,
} = usePackageListActions(refresh, scopedBySubject)

const onScheduled = (type: ExamType) =>
  void router.push(`${sectionPrefixOf(categoryOf(type))}/schedules`)

const activeFilters = computed(() => [
  ...(scopedBySubject.value
    ? []
    : activeFilter('Mata Pelajaran', subjectId, subjectOptions.value)),
  ...activeFilter('Tingkat', gradeId, gradeOptions.value),
  ...activeFilter('Status', status, PACKAGE_STATUS_LABELS),
])
</script>

<template>
  <PageCard
    :title="subjectTitle"
    :back-label="showBack ? 'Kembali ke Paket Soal' : undefined"
    @back="router.push('/exam/packages')"
  >
    <template #actions>
      <Button
        v-if="can('exam-packages.create')"
        class="shrink-0"
        @click="createOpen = true"
      >
        <Plus class="size-4" /> Tambah
      </Button>
    </template>
    <ServiceUnavailable
      v-if="listError"
      :message="listError"
      :retry="() => void refresh()"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filtersPending ? [] : packages"
      :page="page"
      :page-size="pageSize"
      :total-items="totalItems"
      :is-loading="loading || filtersPending"
      item-label="paket"
      :active-filters="activeFilters"
      @row-click="openPackage"
      @update:page="page = $event"
      @update:page-size="changePageSize"
    >
      <template #filters>
        <PackageFilterFields
          v-model:subject-id="subjectId"
          v-model:grade-id="gradeId"
          v-model:status="status"
          :hide-subject="scopedBySubject"
          :subjects="subjectOptions"
          :grades="gradeOptions"
        />
      </template>
      <template #search>
        <SearchInput
          v-model="search"
          label="Cari paket"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            activeFilters.length || search
              ? 'Tidak ada paket yang cocok dengan filter.'
              : 'Belum ada paket soal.'
          "
        />
      </template>
    </DataTable>
    <template #dialogs>
      <PackageListDialogs
        v-model:create-open="createOpen"
        v-model:history-target="historyTarget"
        v-model:submit-target="submitTarget"
        v-model:rename-target="renameTarget"
        v-model:schedule-target="scheduleTarget"
        :default-subject-id="routeSubjectId || undefined"
        :submitting="submitting"
        :submit-error="submitError"
        @created="router.push(`/exam/packages/${$event}`)"
        @confirm-submit="confirmSubmit"
        @renamed="refresh()"
        @scheduled="onScheduled"
      />
    </template>
  </PageCard>
</template>
