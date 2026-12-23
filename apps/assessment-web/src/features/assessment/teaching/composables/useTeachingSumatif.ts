import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import {
  ASSESSMENT_TYPE_ORDER,
  assessmentItemApi,
  type AssessmentItem,
} from '@/features/assessment/assessment-item'
import { createAssessmentItemColumns } from '@/features/assessment/assessment-item/components/itemColumns'

export function useTeachingSumatif(
  teachingAssignmentId: Ref<string>,
  items: Ref<AssessmentItem[]>,
  onRefresh: () => void,
) {
  const { can } = useRoleGuard()
  const canCreate = computed(() => can('assessment-items.create'))
  const canUpdate = computed(() => can('assessment-items.update'))
  const canDelete = computed(() => can('assessment-items.delete'))
  const canExchange = computed(() => can('assessment-items.rdm'))

  const selectedItemId = ref<string | null>(null)
  const dialogOpen = ref(false)
  const exchangeOpen = ref(false)
  const editingItem = ref<AssessmentItem | null>(null)
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  watch(teachingAssignmentId, () => {
    selectedItemId.value = null
    exchangeOpen.value = false
    search.value = ''
    page.value = 1
  })

  const sortedItems = computed(() =>
    [...items.value].sort(
      (left, right) =>
        ASSESSMENT_TYPE_ORDER[left.type] - ASSESSMENT_TYPE_ORDER[right.type] ||
        left.name.localeCompare(right.name, 'id', { numeric: true }),
    ),
  )

  const filteredItems = computed(() => {
    const keyword = search.value.trim().toLowerCase()
    if (!keyword) return sortedItems.value
    return sortedItems.value.filter((item) =>
      `${item.name} ${item.material ?? ''}`.toLowerCase().includes(keyword),
    )
  })

  const selectedItem = computed(
    () =>
      sortedItems.value.find((item) => item.id === selectedItemId.value) ??
      null,
  )

  const emptyMessage = computed(() =>
    search.value.trim()
      ? 'Tidak ada tugas yang cocok dengan pencarian.'
      : 'Belum ada tugas sumatif.',
  )

  function openCreate() {
    editingItem.value = null
    dialogOpen.value = true
  }

  function openEdit(item: AssessmentItem) {
    editingItem.value = item
    dialogOpen.value = true
  }

  function updatePageSize(size: number) {
    pageSize.value = size
    page.value = 1
  }

  const columns = computed(() =>
    createAssessmentItemColumns({
      canUpdate: canUpdate.value,
      canDelete: canDelete.value,
      typeFirst: true,
      nameLabel: 'Nama Tugas',
      showDate: true,
      showStatus: true,
      onGrade: (item) => {
        setTimeout(() => {
          selectedItemId.value = item.id
        }, 0)
      },
      onEdit: openEdit,
      onDelete: async (item, { closeAlert, setLoading }) => {
        setLoading(true)
        try {
          await assessmentItemApi.delete(item.id)
          if (selectedItemId.value === item.id) selectedItemId.value = null
          toast.success('Tugas sumatif berhasil dihapus.')
          closeAlert()
          onRefresh()
        } catch (err) {
          toast.error(
            readServiceError(err, 'Gagal menghapus tugas sumatif.'),
          )
        } finally {
          setLoading(false)
        }
      },
    }),
  )

  return {
    canCreate,
    canExchange,
    selectedItemId,
    selectedItem,
    dialogOpen,
    exchangeOpen,
    editingItem,
    search,
    page,
    pageSize,
    filteredItems,
    emptyMessage,
    columns,
    openCreate,
    updatePageSize,
  }
}
