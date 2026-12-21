<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useQuery } from '@tanstack/vue-query'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
import { getActiveWaves } from '../../landing/api/landingPublicApi'
import AdmissionFilterDialog from '../../shared/components/AdmissionFilterDialog.vue'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import { usePublicGrades } from '../../shared/composables/usePublicGrades'
import { STATUS_LABELS } from '../../shared/constants'
import { admissionKeys } from '../../shared/queryKeys'
import type { AdmissionStatus } from '../../shared/types'
import { listWaves } from '../../waves/api/waveApi'
import ApplicantCredentialsDialog from '../components/ApplicantCredentialsDialog.vue'
import { buildApplicationColumns } from '../components/ApplicationColumns'
import ApplicationFilterControls from '../components/ApplicationFilterControls.vue'
import RegisterApplicantDialog from '../components/RegisterApplicantDialog.vue'
import { useAdminRegistration } from '../composables/useAdminRegistration'
import { useApplicationList } from '../composables/useApplicationList'
import type { ApplicationSummaryDto, RegisterApplicantPayload } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const canCreate = computed(() => can('admissions.create'))

const search = useQueryState('search', queryString(''))
const statusFilter = useQueryState('status', queryString('ALL'))
const waveFilter = useQueryState('wave', queryString('ALL'))
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryInt(50, 1))
const filterOpen = ref(false)
const activeFilterCount = computed(
  () =>
    (statusFilter.value !== 'ALL' ? 1 : 0) +
    (waveFilter.value !== 'ALL' ? 1 : 0),
)

watch([search, statusFilter, waveFilter], () => {
  page.value = 1
})

function parseStatus(val: string): AdmissionStatus | undefined {
  return val in STATUS_LABELS ? (val as AdmissionStatus) : undefined
}

const queryParams = computed(() => ({
  search: search.value.trim() || undefined,
  status: parseStatus(statusFilter.value),
  waveId: waveFilter.value === 'ALL' ? undefined : waveFilter.value,
  page: page.value,
  limit: limit.value,
}))

const listQuery = useApplicationList(queryParams)
const wavesQuery = useQuery({
  queryKey: admissionKeys.waves.list({ limit: 100 }),
  queryFn: () => listWaves({ limit: 100 }),
  staleTime: 60_000,
})
const activeWavesQuery = useQuery({
  queryKey: admissionKeys.public.activeWaves(),
  queryFn: getActiveWaves,
  enabled: canCreate,
  staleTime: 60_000,
})
const gradesQuery = usePublicGrades()

const {
  registerError,
  credentials,
  isRegistering,
  registerApplicant,
  clearCredentials,
} = useAdminRegistration()
const registerOpen = ref(false)
const columns = computed(() => buildApplicationColumns())

const loadError = computed(() =>
  listQuery.isError.value
    ? extractAdmissionError(
        listQuery.error.value,
        'Gagal memuat daftar pendaftar.',
      )
    : null,
)

async function handleRegister(
  payload: RegisterApplicantPayload,
): Promise<void> {
  try {
    await registerApplicant(payload)
    registerOpen.value = false
  } catch {
    return
  }
}

function openRow(row: ApplicationSummaryDto): void {
  void router.push(`/admin/applicants/${row.id}`)
}

function fillForm(): void {
  const appId = credentials.value?.applicationId
  clearCredentials()
  if (appId) void router.push(`/admin/applicants/${appId}/form`)
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Daftar Pendaftar</CardTitle>
        <Button
          v-if="canCreate"
          class="shrink-0"
          @click="registerOpen = true"
        >
          <Plus class="size-4" />
          Tambah Pendaftar
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="listQuery.refetch()"
        />
        <DataTable
          v-else
          :columns="columns"
          :data="listQuery.data.value?.data ?? []"
          :total-items="listQuery.data.value?.meta.total ?? 0"
          :page="page"
          :page-size="limit"
          :is-loading="listQuery.isLoading.value"
          :row-clickable="() => true"
          mobile="cards"
          item-label="pendaftar"
          @update:page="page = $event"
          @update:page-size="(size) => ((limit = size), (page = 1))"
          @row-click="openRow"
        >
          <template #filters>
            <ApplicationFilterControls
              v-model:status-filter="statusFilter"
              v-model:wave-filter="waveFilter"
              :waves="wavesQuery.data.value?.data ?? []"
            />
          </template>
          <template #header-right>
            <SearchInput
              :model-value="search"
              class="sm:w-48"
              label="Cari nama atau no. daftar"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              :model-value="search"
              class="w-full"
              label="Cari nama atau no. daftar"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-filter>
            <AdmissionMobileFilterButton
              :active-count="activeFilterCount"
              @click="filterOpen = true"
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <AdmissionFilterDialog
      v-model:open="filterOpen"
      title="Filter Pendaftar"
      description="Saring daftar pendaftar berdasarkan status dan gelombang."
      :active-count="activeFilterCount"
      @reset="((statusFilter = 'ALL'), (waveFilter = 'ALL'))"
    >
      <ApplicationFilterControls
        v-model:status-filter="statusFilter"
        v-model:wave-filter="waveFilter"
        :waves="wavesQuery.data.value?.data ?? []"
        full-width
      />
    </AdmissionFilterDialog>

    <RegisterApplicantDialog
      v-model:open="registerOpen"
      :waves="activeWavesQuery.data.value?.waves ?? []"
      :grades="gradesQuery.data.value ?? []"
      :is-submitting="isRegistering"
      :error-message="registerError"
      @submit="handleRegister"
    />

    <ApplicantCredentialsDialog
      :open="credentials !== null"
      :credentials="credentials"
      @update:open="!$event && clearCredentials()"
      @fill="fillForm"
    />
  </div>
</template>
