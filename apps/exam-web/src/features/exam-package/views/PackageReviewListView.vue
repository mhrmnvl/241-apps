<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import { AlertCircle, Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import PackageFilterFields from '../components/PackageFilterFields.vue'
import PackageHistoryDialog from '../components/PackageHistoryDialog.vue'
import { buildReviewColumns } from '../components/reviewPackageColumns'
import { usePackageList } from '../composables/usePackageList'
import { examPackageService } from '../services/examPackageService'
import { useExamPackageStore } from '../stores/examPackageStore'
import type { ExamPackageSummary } from '../types'

const router = useRouter()
const store = useExamPackageStore()
const { subjectOptions, gradeOptions } = storeToRefs(store)

const search = ref('')
const subjectId = ref('ALL')
const gradeId = ref('ALL')
const status = ref('SUBMITTED')
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
const filterOpen = ref(false)
const historyTarget = ref<ExamPackageSummary | null>(null)

useBreadcrumbs(() => [
  { title: 'Bank Soal', href: '#' },
  { title: 'Persetujuan Paket' },
])

const { packages, totalItems, loading, listError, filtersPending, refresh } =
  usePackageList({ search, subjectId, gradeId, status }, page, pageSize)

watch([search, subjectId, gradeId], () => (page.value = 1), { flush: 'sync' })

const activeFiltersCount = computed(
  () => (subjectId.value !== 'ALL' ? 1 : 0) + (gradeId.value !== 'ALL' ? 1 : 0),
)
const hasActiveFilter = computed(
  () => search.value.trim() !== '' || activeFiltersCount.value > 0,
)

const resetFilters = () => {
  subjectId.value = 'ALL'
  gradeId.value = 'ALL'
}
const changePageSize = (size: number) => {
  pageSize.value = size
  page.value = 1
}
const openPackage = (pkg: ExamPackageSummary) =>
  void router.push(`/exam/package-approvals/${pkg.id}`)

const columns = computed(() =>
  buildReviewColumns({
    subjectName: store.subjectName,
    gradeName: store.gradeName,
    onOpen: openPackage,
    onHistory: (pkg) => (historyTarget.value = pkg),
  }),
)

onMounted(() => examPackageService.loadReferences())
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Persetujuan Paket</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="listError"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription class="flex items-center justify-between gap-3">
            <span>{{ listError }}</span>
            <Button
              variant="outline"
              size="sm"
              @click="refresh()"
            >
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>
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
              hide-status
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
                hasActiveFilter
                  ? 'Tidak ada paket yang cocok dengan filter.'
                  : 'Tidak ada paket yang menunggu tinjauan.'
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <Dialog
      v-if="filterOpen"
      :open="true"
      @update:open="(value: boolean) => !value && (filterOpen = false)"
    >
      <DialogContent size="md">
        <DialogHeader standard>
          <DialogTitle>Filter Paket</DialogTitle>
          <DialogDescription>
            Pilih mata pelajaran dan tingkat paket.
          </DialogDescription>
        </DialogHeader>
        <DialogBody class="space-y-4">
          <PackageFilterFields
            v-model:subject-id="subjectId"
            v-model:grade-id="gradeId"
            v-model:status="status"
            hide-status
            full-width
            :subjects="subjectOptions"
            :grades="gradeOptions"
          />
        </DialogBody>
        <DialogFooter standard>
          <Button
            type="button"
            variant="outline"
            :disabled="activeFiltersCount === 0"
            @click="resetFilters"
          >
            Atur Ulang
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>

    <PackageHistoryDialog
      v-if="historyTarget"
      :open="true"
      :pkg="historyTarget"
      :subject-name="store.subjectName(historyTarget.subjectId)"
      :grade-name="store.gradeName(historyTarget.gradeId)"
      @update:open="(value: boolean) => !value && (historyTarget = null)"
    />
  </div>
</template>
