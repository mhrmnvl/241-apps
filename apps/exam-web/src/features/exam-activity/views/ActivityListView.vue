<script setup lang="ts">
import { computed, useId } from 'vue'
import { Filter, Plus } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import ActivityListDialogs from '../components/ActivityListDialogs.vue'
import { buildActivityColumns } from '../components/activityListColumns'
import { buildActivityPeriodColumns } from '../components/activityPeriodColumns'
import ActivityReadinessSection from '../components/ActivityReadinessSection.vue'
import { useActivityList } from '../composables/useActivityList'
import { ACTIVITY_STATUSES, activityStatusLabel } from '../types'

const list = useActivityList()
const statusFieldId = useId()

const activityColumns = computed(() =>
  buildActivityColumns({
    canManage: list.canManage.value,
    onOpen: list.open,
    onOpenStatus: list.openStatus,
    onAttach: (item) => {
      list.attachTarget.value = item
    },
  }),
)

const periodColumns = buildActivityPeriodColumns({
  countOf: list.countOf,
  onOpen: list.openPeriod,
})
</script>

<template>
  <PageCard
    :title="list.heading.value"
    :back-label="
      list.hierarchical.value && list.level.value === 'activity'
        ? 'Kembali ke Periode Ujian'
        : undefined
    "
    @back="list.goBack"
  >
    <template #actions>
      <Button
        v-if="list.canManage.value && list.level.value === 'activity'"
        class="shrink-0"
        @click="list.openCreate"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ActivityReadinessSection
      v-if="list.canManage.value && list.level.value === 'activity'"
      v-model:date="list.readinessDate.value"
      :event-id="list.readinessEventId.value"
      :activity-ids="list.inScope.value.map((item) => item.id)"
    />
    <ServiceUnavailable
      v-if="list.error.value !== null"
      :message="list.error.value"
      :retry="list.load"
    />
    <DataTable
      v-else-if="list.level.value === 'period'"
      mobile="cards"
      :columns="periodColumns"
      :data="list.periodRows.value"
      :page="list.page.value"
      :page-size="list.pageSize.value"
      :is-loading="list.loading.value"
      item-label="periode ujian"
      @row-click="(row) => list.openPeriod(row.id)"
      @update:page="list.page.value = $event"
      @update:page-size="list.changePageSize"
    >
      <template #filters>
        <AcademicPeriodFilter v-model:semester-id="list.semesterId.value" />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada kegiatan pada seksi ini." />
      </template>
    </DataTable>
    <DataTable
      v-else
      mobile="cards"
      :columns="activityColumns"
      :data="list.filtered.value"
      :page="list.page.value"
      :page-size="list.pageSize.value"
      :is-loading="list.loading.value"
      item-label="kegiatan"
      @row-click="list.open"
      @update:page="list.page.value = $event"
      @update:page-size="list.changePageSize"
    >
      <template #filters>
        <FloatingLabelField
          label="Status"
          :for="statusFieldId"
          class="w-fit min-w-28"
          floating
        >
          <Select v-model="list.statusFilter.value">
            <SelectTrigger
              :id="statusFieldId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua</SelectItem>
              <SelectItem
                v-for="status in ACTIVITY_STATUSES"
                :key="status"
                :value="status"
              >
                {{ activityStatusLabel(status) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>
      <template #header-right>
        <SearchInput
          v-model="list.search.value"
          class="sm:w-48"
          label="Cari mapel atau tingkat"
        />
      </template>
      <template #mobile-toolbar>
        <SearchInput
          v-model="list.search.value"
          label="Cari mapel atau tingkat"
          class="w-full"
        />
      </template>
      <template #mobile-filter>
        <Button
          variant="outline"
          class="relative shrink-0"
          @click="list.filterOpen.value = true"
        >
          <Filter class="size-4" />
          Filter
          <span
            v-if="list.activeFilters.value"
            class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
          >
            {{ list.activeFilters.value }}
          </span>
        </Button>
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            list.search.value || list.activeFilters.value
              ? 'Tidak ada kegiatan yang cocok dengan filter.'
              : 'Belum ada kegiatan pada seksi ini.'
          "
        />
      </template>
    </DataTable>

    <template #dialogs>
      <ActivityListDialogs
        v-model:filter-open="list.filterOpen.value"
        v-model:status-filter="list.statusFilter.value"
        :status-target="list.statusTarget.value"
        :status-preset="list.statusPreset.value"
        :attach-target="list.attachTarget.value"
        @close-status="list.closeStatus"
        @close-attach="list.attachTarget.value = null"
        @refresh="list.load"
      />
    </template>
  </PageCard>
</template>
