<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { AlertCircle, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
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
import { examBankService } from '@/features/exam-bank/services/examBankService'
import { useExamBankStore } from '@/features/exam-bank/stores/examBankStore'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { examPackageApi } from '../api/examPackageApi'
import PackageCreateDialog from '../components/PackageCreateDialog.vue'
import {
  createPackageSubjectColumns,
  groupPackagesBySubject,
  type PackageSubjectRow,
} from '../components/packageSubjectColumns'
import { examPackageService } from '../services/examPackageService'
import { useExamPackageStore } from '../stores/examPackageStore'
import { queryKeys } from '@/shared/queryKeys'

const router = useRouter()
const { can } = useRoleGuard()
const bankStore = useExamBankStore()
const packageStore = useExamPackageStore()

const search = ref('')
const createOpen = ref(false)
const redirected = ref(false)

const summaryQuery = useQuery({
  queryKey: queryKeys.subjectSummary,
  queryFn: async () => {
    const [, , packages] = await Promise.all([
      examBankService.loadReferences(),
      examPackageService.loadReferences(),
      fetchAllPages((page, limit) =>
        examPackageApi.getPackages({ page, limit }),
      ),
    ])
    return packages
  },
})

const rows = computed<PackageSubjectRow[]>(() => {
  if (!summaryQuery.data.value) return []
  const subjects =
    bankStore.subjectOptions.length > 0
      ? bankStore.subjectOptions
      : packageStore.subjectOptions
  return groupPackagesBySubject(subjects, summaryQuery.data.value, (id) => {
    const fromBank = bankStore.subjectName(id)
    return fromBank !== '-' ? fromBank : packageStore.subjectName(id)
  })
})

watch(
  [rows, () => summaryQuery.isPending.value, () => bankStore.manageAll],
  ([list, pending, manageAll]) => {
    if (pending || redirected.value || manageAll) return
    if (list.length === 1) {
      redirected.value = true
      void router.replace(`/exam/packages/subjects/${list[0].id}`)
    }
  },
  { immediate: true },
)

const filteredRows = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return rows.value
  return rows.value.filter((row) => row.name.toLowerCase().includes(keyword))
})

const loadError = computed(() =>
  summaryQuery.error.value
    ? readServiceError(
        summaryQuery.error.value,
        'Gagal memuat daftar paket soal.',
      )
    : null,
)

function openSubject(row: PackageSubjectRow) {
  void router.push(`/exam/packages/subjects/${row.id}`)
}

const columns = createPackageSubjectColumns(openSubject)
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
          v-if="can('exam-packages.create')"
          class="shrink-0"
          @click="createOpen = true"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="loadError"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription class="flex items-center justify-between gap-3">
            <span>{{ loadError }}</span>
            <Button
              variant="outline"
              size="sm"
              @click="summaryQuery.refetch()"
            >
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="filteredRows"
          :is-loading="summaryQuery.isPending.value"
          item-label="mata pelajaran"
          hide-pagination
          :row-clickable="() => true"
          @row-click="openSubject"
        >
          <template #header-right>
            <SearchInput
              v-model="search"
              class="sm:w-48"
              label="Cari mata pelajaran"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              label="Cari mata pelajaran"
              class="w-full"
            />
          </template>
          <template #empty>
            <DataTableEmpty
              :message="
                search
                  ? 'Tidak ada mata pelajaran yang cocok.'
                  : 'Belum ada mata pelajaran.'
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <PackageCreateDialog
      v-if="createOpen"
      :open="createOpen"
      @update:open="createOpen = $event"
      @created="router.push(`/exam/packages/${$event}`)"
    />
  </div>
</template>
