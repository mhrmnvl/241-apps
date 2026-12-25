<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import { Filter, Plus } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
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

const router = useRouter()
const { hasPermission } = useAuthSession()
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
  activeFiltersCount,
  resetFilters,
  changePageSize,
} = usePackageListScope()

const filterOpen = ref(false)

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
</script>

<template>
  <PageCard
    :title="subjectTitle"
    :back-label="showBack ? 'Kembali ke Paket Soal' : undefined"
    @back="router.push('/exam/packages')"
  >
    <template #actions>
      <Button
        v-if="hasPermission('exam-packages.create')"
        class="shrink-0"
        @click="createOpen = true"
      >
        <Plus class="size-4" />
        Tambah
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
      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-48"
          label="Cari paket"
        />
      </template>
      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          label="Cari paket"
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
            activeFiltersCount || search
              ? 'Tidak ada paket yang cocok dengan filter.'
              : 'Belum ada paket soal.'
          "
        />
      </template>
    </DataTable>

    <template #dialogs>
      <PackageListDialogs
        v-model:filter-open="filterOpen"
        v-model:subject-id="subjectId"
        v-model:grade-id="gradeId"
        v-model:status="status"
        v-model:create-open="createOpen"
        v-model:history-target="historyTarget"
        v-model:submit-target="submitTarget"
        v-model:rename-target="renameTarget"
        v-model:schedule-target="scheduleTarget"
        :hide-subject="scopedBySubject"
        :default-subject-id="routeSubjectId || undefined"
        :subjects="subjectOptions"
        :grades="gradeOptions"
        :active-filters-count="activeFiltersCount"
        :submitting="submitting"
        :submit-error="submitError"
        @reset-filters="resetFilters"
        @created="router.push(`/exam/packages/${$event}`)"
        @confirm-submit="confirmSubmit"
        @renamed="refresh()"
        @scheduled="onScheduled"
      />
    </template>
  </PageCard>
</template>
