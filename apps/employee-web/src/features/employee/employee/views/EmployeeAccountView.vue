<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import { useActivePositions } from '../../position/composables/usePositions'
import { useAllPositionCategories } from '../../position-category/composables/usePositionCategories'
import { createAccountColumns } from '../components/accountColumns'
import EmployeeAccountFilterBar from '../components/EmployeeAccountFilterBar.vue'
import EmployeeAccountFilterDialog from '../components/EmployeeAccountFilterDialog.vue'
import { useEmployeeAccounts } from '../composables/useEmployeeAccounts'
import { useEmployeeMutations } from '../composables/useEmployeeMutations'
import type { Employee } from '../types'

const { can } = useRoleGuard()
const {
  page,
  pageSize,
  keyword,
  categoryFilter,
  positionFilter,
  statusFilter,
  listQuery,
  resetFilters,
} = useEmployeeAccounts()

const categoriesQuery = useAllPositionCategories()
const positionsQuery = useActivePositions()
const positionCategories = computed(() => categoriesQuery.data.value ?? [])
const positions = computed(() => positionsQuery.data.value ?? [])
const { toggleActiveMutation, deleteMutation } = useEmployeeMutations()

const isFilterDialogOpen = ref(false)
const employees = computed(() => listQuery.data.value?.data ?? [])
const totalItems = computed(() => listQuery.data.value?.total ?? 0)
const loadError = computed(() =>
  listQuery.isError.value
    ? readServiceError(listQuery.error.value, 'Gagal memuat akun pegawai.')
    : null,
)
const activeFiltersCount = computed(() => {
  let count = 0
  if (categoryFilter.value !== 'all') count += 1
  if (positionFilter.value !== 'all') count += 1
  if (statusFilter.value !== 'all') count += 1
  return count
})

const columns = computed(() =>
  createAccountColumns({
    canUpdate: can('employees.update'),
    canDelete: can('employees.delete'),
    onToggleActive: async (employee: Employee, nextActive: boolean) => {
      try {
        await toggleActiveMutation.mutateAsync({
          id: employee.id,
          isActive: nextActive,
        })
        toast.success(
          `Status akun berhasil diubah menjadi ${nextActive ? 'Aktif' : 'Nonaktif'}`,
        )
      } catch (error: unknown) {
        notifyEmployeeError(error, 'Gagal mengubah status akun guru')
      }
    },
    onDelete: async (employee: Employee, callbacks: DeleteActionCallbacks) => {
      callbacks.setLoading(true)
      try {
        await deleteMutation.mutateAsync(employee.id)
        toast.success('Akun guru berhasil dihapus')
        callbacks.closeAlert()
      } catch (error: unknown) {
        notifyEmployeeError(error, 'Gagal menghapus akun guru')
      } finally {
        callbacks.setLoading(false)
      }
    },
  }),
)
</script>

<template>
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Akun Pegawai</CardTitle>
      </CardHeader>

      <CardContent variant="standard">
        <EmployeeAccountFilterBar
          :position-categories="positionCategories"
          :positions="positions"
          :category-filter="categoryFilter"
          :position-filter="positionFilter"
          :status-filter="statusFilter"
          :active-filters-count="activeFiltersCount"
          @update:category-filter="
            (next) => {
              categoryFilter = next
              page = 1
            }
          "
          @update:position-filter="
            (next) => {
              positionFilter = next
              page = 1
            }
          "
          @update:status-filter="
            (next) => {
              statusFilter = next
              page = 1
            }
          "
          @open-filter-dialog="isFilterDialogOpen = true"
        />

        <Alert
          v-if="loadError"
          variant="destructive"
        >
          <AlertTitle>Gagal Memuat Data</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-4">
            <span>{{ loadError }}</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void listQuery.refetch()"
            >
              Coba Lagi
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="employees"
          :is-loading="listQuery.isPending.value"
          :total-items="totalItems"
          :page="page"
          :page-size="pageSize"
          item-label="akun guru"
          @update:page="page = $event"
          @update:page-size="
            (next) => {
              pageSize = next
              page = 1
            }
          "
        >
          <template #header-right>
            <SearchInput
              :model-value="keyword"
              label="Cari guru"
              @update:model-value="
                (next) => {
                  keyword = next ?? ''
                  page = 1
                }
              "
            />
          </template>
          <template #empty>
            <DataTableEmpty message="Belum ada akun pegawai terdaftar." />
          </template>
        </DataTable>
      </CardContent>
    </Card>

    <EmployeeAccountFilterDialog
      v-model:open="isFilterDialogOpen"
      :position-categories="positionCategories"
      :positions="positions"
      :category-filter="categoryFilter"
      :position-filter="positionFilter"
      :status-filter="statusFilter"
      @update:category-filter="
        (next) => {
          categoryFilter = next
          page = 1
        }
      "
      @update:position-filter="
        (next) => {
          positionFilter = next
          page = 1
        }
      "
      @update:status-filter="
        (next) => {
          statusFilter = next
          page = 1
        }
      "
      @reset="resetFilters"
    />
  </div>
</template>
