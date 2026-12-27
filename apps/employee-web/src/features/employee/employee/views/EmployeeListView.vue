<script setup lang="ts">
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import {
  ImportExportActions,
  ImportExportDialog,
} from '@mts241alikhlash/platform/import-export'
import { ImportPreviewDialog } from '@mts241alikhlash/platform/import-preview'
import EmployeeEditDialog from '../components/EmployeeEditDialog.vue'
import { useEmployeeListView } from '../composables/useEmployeeListView'
import { employeeImportExportLabels } from '../importExportLabels'
import { employeeImportColumns } from '../importPreviewColumns'

const view = useEmployeeListView()
</script>

<template>
  <PageCard title="Daftar Pegawai">
    <template #actions>
      <ImportExportActions
        create-label="Tambah Pegawai"
        :can-create="view.canCreate.value"
        :can-import="view.canImport.value"
        @create="void view.router.push('/staff/create')"
        @open-import-export="view.importExport.isImportExportOpen.value = true"
      />
    </template>

    <ServiceUnavailable
      v-if="view.loadError.value"
      :message="view.loadError.value"
      :retry="() => void view.listQuery.refetch()"
      :is-retrying="view.listQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="view.columns.value"
      :data="view.employees.value"
      :is-loading="view.listQuery.isPending.value"
      :total-items="view.totalItems.value"
      :page="view.page.value"
      :page-size="view.pageSize.value"
      item-label="pegawai"
      @update:page="view.page.value = $event"
      @update:page-size="view.setPageSize"
    >
      <template #filters>
        <SelectFilter
          v-if="view.canReadPositions.value"
          :model-value="view.positionCategoryId.value"
          label="Kategori"
          :options="[
            { value: '', label: 'Semua Kategori' },
            ...view.positionCategories.value.map((category) => ({
              value: category.id,
              label: category.name,
            })),
          ]"
          @update:model-value="view.setCategoryFilter"
        />
        <SelectFilter
          :model-value="view.statusFilter.value"
          label="Status"
          :options="[
            { value: 'all', label: 'Semua Status' },
            { value: 'active', label: 'Aktif' },
            { value: 'inactive', label: 'Nonaktif' },
          ]"
          @update:model-value="view.setStatusFilter"
        />
      </template>
      <template #header-right>
        <SearchInput
          :model-value="view.keyword.value"
          label="Cari pegawai"
          @update:model-value="view.setKeyword"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada data pegawai terdaftar." />
      </template>
    </DataTable>

    <template #dialogs>
      <EmployeeEditDialog
        v-if="view.canUpdate.value"
        v-model:open="view.isEditOpen.value"
        :edit-data="view.editingItem.value"
        :is-saving="view.isSaving.value"
        :form-error="view.formError.value"
        @save="view.handleSaveEdit"
      />
      <ImportExportDialog
        v-if="view.canImport.value"
        v-model:open="view.importExport.isImportExportOpen.value"
        :is-processing="view.importExport.isImporting.value"
        :labels="employeeImportExportLabels"
        :hide-export="!view.canReadPersonal.value"
        @download-template="void view.importExport.downloadTemplate()"
        @export-data="void view.importExport.exportData()"
        @import-data="void view.importExport.handleFileUpload($event)"
      />
      <ImportPreviewDialog
        v-model:open="view.importExport.isConflictDialogOpen.value"
        :rows="view.importExport.conflictRows.value"
        :columns="employeeImportColumns"
        :loading="view.importExport.isResolvingConflicts.value"
        default-action="update"
        @resolve="void view.importExport.handleResolveConflicts($event)"
      />
    </template>
  </PageCard>
</template>
