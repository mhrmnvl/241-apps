<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import { useActivePositions } from '../../position/composables/usePositions'
import { useAllPositionCategories } from '../../position-category/composables/usePositionCategories'
import { createAccountColumns } from '../components/accountColumns'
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
} = useEmployeeAccounts()

const categoriesQuery = useAllPositionCategories()
const positionsQuery = useActivePositions()
const positionCategories = computed(() => categoriesQuery.data.value ?? [])
const positions = computed(() => positionsQuery.data.value ?? [])
const { toggleActiveMutation, deleteMutation } = useEmployeeMutations()

const employees = computed(() => listQuery.data.value?.data ?? [])
const totalItems = computed(() => listQuery.data.value?.total ?? 0)
const loadError = computed(() =>
  listQuery.isError.value
    ? readServiceError(listQuery.error.value, 'Gagal memuat akun pegawai.')
    : null,
)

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
        notifyEmployeeError(error, 'Gagal mengubah status akun pegawai')
      }
    },
    onDelete: async (employee: Employee, callbacks: DeleteActionCallbacks) => {
      callbacks.setLoading(true)
      try {
        await deleteMutation.mutateAsync(employee.id)
        toast.success('Akun pegawai berhasil dihapus')
        callbacks.closeAlert()
      } catch (error: unknown) {
        notifyEmployeeError(error, 'Gagal menghapus akun pegawai')
      } finally {
        callbacks.setLoading(false)
      }
    },
  }),
)
</script>

<template>
  <PageCard title="Akun Pegawai">
    <ServiceUnavailable
      v-if="loadError"
      :message="loadError"
      :retry="() => void listQuery.refetch()"
      :is-retrying="listQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="employees"
      :is-loading="listQuery.isPending.value"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      item-label="akun pegawai"
      @update:page="page = $event"
      @update:page-size="
        (next) => {
          pageSize = next
          page = 1
        }
      "
    >
      <template #filters>
        <SelectFilter
          v-if="can('positions.read')"
          :model-value="categoryFilter"
          label="Kategori"
          :options="[
            { value: 'all', label: 'Semua Kategori' },
            ...positionCategories.map((category) => ({
              value: category.id,
              label: category.name,
            })),
          ]"
          @update:model-value="
            (next) => {
              categoryFilter = next
              page = 1
            }
          "
        />
        <SelectFilter
          v-if="can('positions.read')"
          :model-value="positionFilter"
          label="Jabatan"
          :options="[
            { value: 'all', label: 'Semua Jabatan' },
            ...positions.map((position) => ({
              value: position.id,
              label: position.name,
            })),
          ]"
          @update:model-value="
            (next) => {
              positionFilter = next
              page = 1
            }
          "
        />
        <SelectFilter
          :model-value="statusFilter"
          label="Status"
          :options="[
            { value: 'all', label: 'Semua Status' },
            { value: 'active', label: 'Aktif' },
            { value: 'inactive', label: 'Nonaktif' },
          ]"
          @update:model-value="
            (next) => {
              statusFilter = next
              page = 1
            }
          "
        />
      </template>
      <template #header-right>
        <SearchInput
          :model-value="keyword"
          label="Cari pegawai"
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
  </PageCard>
</template>
