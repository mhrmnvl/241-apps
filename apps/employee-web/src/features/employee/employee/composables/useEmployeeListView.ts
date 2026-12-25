import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import { useAllPositionCategories } from '../../position-category/composables/usePositionCategories'
import { createEmployeeColumns } from '../components/employeeColumns'
import type { Employee, UpdateEmployeeInput } from '../types'
import { useEmployeeImportExport } from './useEmployeeImportExport'
import { useEmployeeMutations } from './useEmployeeMutations'
import { useEmployees } from './useEmployees'

export function useEmployeeListView() {
  const router = useRouter()
  const { can } = useRoleGuard()
  const employeesState = useEmployees()
  const categoriesQuery = useAllPositionCategories()
  const mutations = useEmployeeMutations()

  const exportParams = computed(() => ({
    search: employeesState.queryParams.value.search,
    isActive: employeesState.queryParams.value.isActive,
  }))
  const importExport = useEmployeeImportExport({
    exportParams,
    onImportSuccess: mutations.invalidateEmployees,
  })

  const isEditOpen = ref(false)
  const editingItem = ref<Employee | null>(null)
  const formError = ref<string | null>(null)
  const isFilterDialogOpen = ref(false)

  const canCreate = computed(() => can('employees.create'))
  const canUpdate = computed(() => can('employees.update'))
  const canReadPersonal = computed(() => can('employees.read-personal'))
  const canImport = computed(
    () => can('employees.create') && can('employees.update'),
  )
  const positionCategories = computed(() => categoriesQuery.data.value ?? [])
  const employees = computed(
    () => employeesState.listQuery.data.value?.data ?? [],
  )
  const totalItems = computed(
    () => employeesState.listQuery.data.value?.meta.total ?? 0,
  )
  const isSaving = computed(
    () =>
      mutations.updateMutation.isPending.value ||
      mutations.replacePrimaryPositionMutation.isPending.value,
  )
  const loadError = computed(() =>
    employeesState.listQuery.isError.value
      ? readServiceError(
          employeesState.listQuery.error.value,
          'Gagal memuat data guru.',
        )
      : null,
  )
  const activeFiltersCount = computed(() => {
    let count = 0
    if (employeesState.positionCategoryId.value) count += 1
    if (employeesState.statusFilter.value !== 'all') count += 1
    return count
  })

  async function handleSaveEdit(payload: {
    id: string
    data: UpdateEmployeeInput
    positionChange: {
      employeeId: string
      positionId: string
      oldPositionLinkId: string | null
    } | null
  }) {
    formError.value = null
    try {
      await mutations.updateMutation.mutateAsync({
        id: payload.id,
        data: payload.data,
      })
      if (payload.positionChange) {
        await mutations.replacePrimaryPositionMutation.mutateAsync(
          payload.positionChange,
        )
      }
      toast.success('Data guru berhasil diperbarui')
      isEditOpen.value = false
    } catch (error: unknown) {
      formError.value = readServiceError(error, 'Gagal menyimpan data guru.')
    }
  }

  async function handleDelete(
    employee: Employee,
    callbacks: DeleteActionCallbacks,
  ) {
    callbacks.setLoading(true)
    try {
      await mutations.deleteMutation.mutateAsync(employee.id)
      toast.success('Pegawai berhasil dihapus')
      callbacks.closeAlert()
    } catch (error: unknown) {
      notifyEmployeeError(error, 'Gagal menghapus data guru')
    } finally {
      callbacks.setLoading(false)
    }
  }

  function setCategoryFilter(next: string) {
    employeesState.positionCategoryId.value = next
    employeesState.page.value = 1
  }

  function setStatusFilter(next: 'all' | 'active' | 'inactive') {
    employeesState.statusFilter.value = next
    employeesState.page.value = 1
  }

  function setKeyword(next: string | undefined) {
    employeesState.keyword.value = next ?? ''
    employeesState.page.value = 1
  }

  function setPageSize(next: number) {
    employeesState.pageSize.value = next
    employeesState.page.value = 1
  }

  const columns = computed(() =>
    createEmployeeColumns({
      canReadPersonal: canReadPersonal.value,
      canUpdate: can('employees.update'),
      canDelete: can('employees.delete'),
      onViewDetail: (employee) => {
        const uid = employee.user?.id ?? employee.userId
        if (uid) void router.push(`/profile/EMPLOYEE/${uid}`)
      },
      onEdit: (employee) => {
        editingItem.value = employee
        formError.value = null
        isEditOpen.value = true
      },
      onDelete: handleDelete,
    }),
  )

  return {
    router,
    ...employeesState,
    positionCategories,
    employees,
    totalItems,
    isSaving,
    loadError,
    activeFiltersCount,
    canCreate,
    canUpdate,
    canReadPersonal,
    canImport,
    importExport,
    isEditOpen,
    editingItem,
    formError,
    isFilterDialogOpen,
    columns,
    handleSaveEdit,
    setCategoryFilter,
    setStatusFilter,
    setKeyword,
    setPageSize,
  }
}
