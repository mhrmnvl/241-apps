<script setup lang="ts">
import { computed } from 'vue'
import {
  ConfirmDialog,
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { emptyTeachingAssignmentColumns } from '../components/emptyTeachingAssignmentColumns'
import { useEmptyTeachingAssignments } from '../composables/useEmptyTeachingAssignments'

const { query, semesterId, options, selected, busy, confirm } =
  useEmptyTeachingAssignments()
const columns = computed(() =>
  emptyTeachingAssignmentColumns((row) => {
    selected.value = row
  }, busy.value),
)
</script>

<template>
  <PageCard title="Penugasan Kosong">
    <ServiceUnavailable
      v-if="query.isError.value"
      subject="Penugasan kosong"
      message="Daftar penugasan kosong belum bisa dimuat."
      :retry="() => query.refetch()"
      :is-retrying="query.isFetching.value"
    />
    <DataTable
      v-if="!query.isError.value || query.data.value"
      mobile="cards"
      :columns="columns"
      :data="query.data.value?.assignments ?? []"
      :is-loading="query.isPending.value"
      item-label="penugasan"
      hide-pagination
    >
      <template #filters>
        <SelectFilter
          v-if="options.length"
          v-model="semesterId"
          label="Semester"
          :options="options"
          :disabled="busy"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            options.length
              ? 'Tidak ada penugasan kosong pada semester ini.'
              : 'Belum ada semester.'
          "
        />
      </template>
    </DataTable>
    <template #dialogs>
      <ConfirmDialog
        v-if="selected"
        open
        destructive
        :busy="busy"
        :title="`Hapus penugasan ${selected.teacherName} untuk ${selected.subjectName} di kelas ${selected.classroomCode}?`"
        description="Penugasan yang sudah dihapus tidak bisa dikembalikan."
        confirm-label="Hapus"
        @update:open="selected = null"
        @confirm="confirm"
      />
    </template>
  </PageCard>
</template>
