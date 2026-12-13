<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import { Filter, Plus } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
import { examPackageService } from '../services/examPackageService'
import { useExamPackageStore } from '../stores/examPackageStore'

const router = useRouter()
const { hasPermission } = useAuthSession()
const store = useExamPackageStore()
const { subjectOptions, gradeOptions } = storeToRefs(store)

const search = ref('')
const subjectId = ref('ALL')
const gradeId = ref('ALL')
const status = ref('ALL')
const page = ref(1)
const pageSize = ref(25)
const filterOpen = ref(false)

const { packages, totalItems, loading, listError, filtersPending, refresh } =
  usePackageList({ search, subjectId, gradeId, status }, page, pageSize)

const {
  createOpen,
  renameTarget,
  scheduleTarget,
  submitTarget,
  submitting,
  submitError,
  columns,
  openPackage,
  confirmSubmit,
} = usePackageListActions(refresh)

const onScheduled = (type: ExamType) =>
  void router.push(`${sectionPrefixOf(categoryOf(type))}/schedules`)

watch(
  [search, subjectId, gradeId, status],
  () => {
    page.value = 1
  },
  { flush: 'sync' },
)

const activeFiltersCount = computed(
  () =>
    [subjectId, gradeId, status].filter((filter) => filter.value !== 'ALL')
      .length,
)

function resetFilters() {
  subjectId.value = 'ALL'
  gradeId.value = 'ALL'
  status.value = 'ALL'
}

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}

onMounted(() => examPackageService.loadReferences())
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Paket Soal</CardTitle>
        <Button
          v-if="hasPermission('exam-packages.create')"
          class="shrink-0"
          @click="createOpen = true"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>
      <CardContent
        class="flex min-h-0 flex-1 flex-col overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="listError"
          class="space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">{{ listError }}</p>
          <Button
            variant="outline"
            @click="refresh()"
          >
            Coba lagi
          </Button>
        </div>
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
      </CardContent>
      <CardFooter plain />
    </Card>

    <PackageListDialogs
      v-model:filter-open="filterOpen"
      v-model:subject-id="subjectId"
      v-model:grade-id="gradeId"
      v-model:status="status"
      v-model:create-open="createOpen"
      v-model:submit-target="submitTarget"
      v-model:rename-target="renameTarget"
      v-model:schedule-target="scheduleTarget"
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
  </div>
</template>
