<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Send, Undo2 } from '@lucide/vue'
import { toast } from 'vue-sonner'
import {
  ConfirmDialog,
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
import { buildReportCardColumns } from '../components/reportCardColumns'
import { useReportCardList } from '../composables/useReportCardList'
import type { ReportCardDto } from '../types'

const state = useReportCardList()
const filterOpen = ref(false)
const confirmOpen = ref(false)
const confirmMode = ref<'publish' | 'unpublish'>('publish')

function handleRowToggle(reportCard: ReportCardDto) {
  if (
    !reportCard.isPublished &&
    (reportCard.totalAverage === null || reportCard.totalAverage === undefined)
  ) {
    toast.error('Rapor belum bisa diterbitkan karena belum ada nilai.')
    return
  }
  void state.togglePublish(reportCard.id, reportCard.isPublished)
}

const tableColumns = computed(() =>
  buildReportCardColumns({
    canPublish: state.canPublish.value,
    onTogglePublish: handleRowToggle,
  }),
)

function openConfirm() {
  confirmMode.value = state.allPublished.value ? 'unpublish' : 'publish'
  confirmOpen.value = true
}

async function runConfirm() {
  if (confirmMode.value === 'unpublish') await state.unpublishClass()
  else await state.publishClass()
  confirmOpen.value = false
}
</script>

<template>
  <PageCard title="Rapor Siswa">
    <template #actions>
      <Button
        v-if="state.classroomId.value && state.canPublish.value"
        class="shrink-0"
        :disabled="state.isPublishing.value || state.rows.value.length === 0"
        @click="openConfirm"
      >
        <component
          :is="state.allPublished.value ? Undo2 : Send"
          class="size-4"
        />
        {{ state.allPublished.value ? 'Batalkan' : 'Terbitkan' }}
      </Button>
    </template>

    <ServiceUnavailable
      v-if="state.failure.isLoadingError.value"
      subject="Daftar rapor"
      message="Terjadi gangguan saat mengambil daftar rapor."
      :retry="state.failure.refetch"
      :is-retrying="state.failure.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="state.rows.value"
      :is-loading="state.loading.value"
      item-label="rapor"
      filter-column="name"
      filter-placeholder="Cari nama siswa"
      hide-pagination
    >
      <template #filters>
        <ClassroomScopeFilters
          v-model:semester-id="state.selectedSemesterId.value"
          v-model:grade-id="state.selectedGradeId.value"
          v-model:classroom-id="state.selectedClassroomId.value"
          :semesters="state.semesters.value"
          :grade-options="state.gradeOptions.value"
          :classrooms="state.classroomOptions.value"
          without-all
        />
      </template>
      <template #mobile-filter>
        <Button
          variant="outline"
          class="shrink-0"
          @click="filterOpen = true"
        >
          <Filter class="size-4" />
          Filter
        </Button>
      </template>
      <template #empty>
        <DataTableEmpty :message="state.emptyMessage.value" />
      </template>
    </DataTable>

    <template #dialogs>
      <ClassroomScopeFilterDialog
        v-model:open="filterOpen"
        v-model:semester-id="state.selectedSemesterId.value"
        v-model:grade-id="state.selectedGradeId.value"
        v-model:classroom-id="state.selectedClassroomId.value"
        :semesters="state.semesters.value"
        :grade-options="state.gradeOptions.value"
        :classrooms="state.classroomOptions.value"
        without-all
      />
      <ConfirmDialog
        :open="confirmOpen"
        :title="
          confirmMode === 'unpublish'
            ? 'Batalkan Penerbitan Rapor?'
            : 'Terbitkan Rapor?'
        "
        :description="
          confirmMode === 'unpublish'
            ? 'Semua rapor yang sudah terbit di kelas ini dikembalikan ke draf dan tidak lagi terlihat oleh siswa dan orang tua. Lanjutkan?'
            : 'Rapor yang sudah punya nilai di kelas ini akan diterbitkan dan langsung terlihat oleh siswa dan orang tua. Lanjutkan?'
        "
        :confirm-label="
          state.isPublishing.value ? 'Memproses...' : 'Ya, Lanjutkan'
        "
        :busy="state.isPublishing.value"
        @update:open="confirmOpen = $event"
        @confirm="runConfirm"
      />
    </template>
  </PageCard>
</template>
