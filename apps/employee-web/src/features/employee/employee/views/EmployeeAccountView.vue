<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  activeFilter,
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

const STATUS_OPTIONS = [
  { value: 'all', label: 'Semua Status' },
  { value: 'active', label: 'Aktif' },
  { value: 'inactive', label: 'Nonaktif' },
] as const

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

const activeFilters = computed(() => [
  ...activeFilter('Kategori', categoryFilter, positionCategories.value, 'all'),
  ...activeFilter('Jabatan', positionFilter, positions.value, 'all'),
  ...activeFilter('Status', statusFilter, STATUS_OPTIONS, 'all'),
])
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
      :active-filters="activeFilters"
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
          v-model="categoryFilter"
          label="Kategori"
          :options="[
            { value: 'all', label: 'Semua Kategori' },
            ...positionCategories.map((category) => ({
              value: category.id,
              label: category.name,
            })),
          ]"
        />
        <SelectFilter
          v-if="can('positions.read')"
          v-model="positionFilter"
          label="Jabatan"
          :options="[
            { value: 'all', label: 'Semua Jabatan' },
            ...positions.map((position) => ({
              value: position.id,
              label: position.name,
            })),
          ]"
        />
        <SelectFilter
          v-model="statusFilter"
          label="Status"
          :options="STATUS_OPTIONS"
        />
      </template>
      <template #search>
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
