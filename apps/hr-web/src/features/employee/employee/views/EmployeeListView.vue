<script setup lang="ts">
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  ImportExportActions,
  ImportExportDialog,
} from '@mts241alikhlash/platform/import-export'
import { ImportPreviewDialog } from '@mts241alikhlash/platform/import-preview'
import EmployeeEditDialog from '../components/EmployeeEditDialog.vue'
import EmployeeFilterBar from '../components/EmployeeFilterBar.vue'
import EmployeeFilterDialog from '../components/EmployeeFilterDialog.vue'
import { useEmployeeListView } from '../composables/useEmployeeListView'
import { employeeImportExportLabels } from '../importExportLabels'
import { employeeImportColumns } from '../importPreviewColumns'

const view = useEmployeeListView()
</script>

<template>
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Daftar Pegawai</CardTitle>
        <ImportExportActions
          create-label="Tambah Pegawai"
          :can-create="view.canCreate.value"
          :can-import="view.canImport.value"
          @create="void view.router.push('/staff/create')"
          @open-import-export="
            view.importExport.isImportExportOpen.value = true
          "
        />
      </CardHeader>

      <CardContent variant="standard">
        <EmployeeFilterBar
          :position-categories="view.positionCategories.value"
          :position-category-id="view.positionCategoryId.value"
          :status-filter="view.statusFilter.value"
          :active-filters-count="view.activeFiltersCount.value"
          @update:position-category-id="view.setCategoryFilter"
          @update:status-filter="view.setStatusFilter"
          @open-filter-dialog="view.isFilterDialogOpen.value = true"
        />

        <Alert
          v-if="view.loadError.value"
          variant="destructive"
        >
          <AlertTitle>Gagal Memuat Data</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-4">
            <span>{{ view.loadError.value }}</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void view.listQuery.refetch()"
            >
              Coba Lagi
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="view.columns.value"
          :data="view.employees.value"
          :is-loading="view.listQuery.isPending.value"
          :total-items="view.totalItems.value"
          :page="view.page.value"
          :page-size="view.pageSize.value"
          item-label="guru"
          @update:page="view.page.value = $event"
          @update:page-size="view.setPageSize"
        >
          <template #header-right>
            <SearchInput
              :model-value="view.keyword.value"
              label="Cari guru"
              @update:model-value="view.setKeyword"
            />
          </template>
          <template #empty>
            <DataTableEmpty message="Belum ada data pegawai terdaftar." />
          </template>
        </DataTable>
      </CardContent>
    </Card>

    <EmployeeFilterDialog
      v-model:open="view.isFilterDialogOpen.value"
      :position-categories="view.positionCategories.value"
      :position-category-id="view.positionCategoryId.value"
      :status-filter="view.statusFilter.value"
      @update:position-category-id="view.setCategoryFilter"
      @update:status-filter="view.setStatusFilter"
      @reset="view.resetFilters"
    />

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
  </div>
</template>
