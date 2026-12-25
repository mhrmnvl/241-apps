<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, onMounted, ref, watch } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Plus } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import { buildEventColumns } from '../components/eventColumns'
import EventFormDialog from '../components/EventFormDialog.vue'
import { useEventList } from '../composables/useEventList'
import { EVENT_STATUSES, eventStatusLabel } from '../types'
import type { ExamEvent } from '../types'

const { hasPermission } = useAuthSession()

const statusOptions = [
  { value: 'ALL', label: 'Semua' },
  ...EVENT_STATUSES.map((value) => ({ value, label: eventStatusLabel(value) })),
]

const status = ref('ALL')
const semesterId = ref('')
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
const formOpen = ref(false)
const editing = ref<ExamEvent | null>(null)

const { events, totalItems, loading, listError, filtersPending, refresh } =
  useEventList({ status, semesterId }, page, pageSize)

const canManage = computed(() => hasPermission('exam-events.manage'))

const openEdit = (event: ExamEvent) => {
  editing.value = event
  formOpen.value = true
}

const columns = computed(() =>
  buildEventColumns({
    canManage: canManage.value,
    onEdit: openEdit,
  }),
)

function openCreate() {
  editing.value = null
  formOpen.value = true
}

watch(
  [status, semesterId],
  () => {
    page.value = 1
  },
  { flush: 'sync' },
)

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}

onMounted(refresh)
</script>

<template>
  <PageCard title="Periode Ujian">
    <template #actions>
      <Button
        v-if="canManage && semesterId"
        class="shrink-0"
        @click="openCreate"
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
      :data="filtersPending ? [] : events"
      :page="page"
      :page-size="pageSize"
      :total-items="totalItems"
      :is-loading="loading || filtersPending"
      item-label="periode ujian"
      :row-clickable="() => canManage"
      @row-click="(event) => canManage && openEdit(event)"
      @update:page="page = $event"
      @update:page-size="changePageSize"
    >
      <template #filters>
        <AcademicPeriodFilter v-model:semester-id="semesterId" />
        <SelectFilter
          v-model="status"
          label="Status"
          :options="statusOptions"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada periode ujian pada semester ini." />
      </template>
    </DataTable>

    <template #dialogs>
      <EventFormDialog
        v-if="formOpen"
        v-model:open="formOpen"
        :semester-id="semesterId"
        :event="editing"
        @saved="refresh()"
      />
    </template>
  </PageCard>
</template>
