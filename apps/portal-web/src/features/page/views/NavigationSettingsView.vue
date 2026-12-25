<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import NavigationCreateForm from '../components/NavigationCreateForm.vue'
import NavigationOrderList from '../components/NavigationOrderList.vue'
import {
  useNavigationListQuery,
  useNavigationMutations,
} from '../composables/useNavigation'
import { usePagesListQuery } from '../composables/usePages'
import type { CreateNavItemInput, NavItem } from '../types'

const { can } = useRoleGuard()
const navQuery = useNavigationListQuery()
const pagesQuery = usePagesListQuery()
const { createMutation, updateMutation, reorderMutation, deleteMutation } =
  useNavigationMutations()

const orderedItems = ref<NavItem[]>([])

watch(
  () => navQuery.data.value,
  (list) => {
    orderedItems.value = list ? [...list] : []
  },
  { immediate: true },
)

const pages = computed(() => pagesQuery.data.value ?? [])
const publishedPages = computed(() =>
  pages.value.filter((page) => page.status === 'PUBLISHED'),
)
const canManage = computed(() => can('portal-pages.update'))
const loadFailed = computed(
  () => navQuery.isLoadingError.value || pagesQuery.isLoadingError.value,
)
const isRetrying = computed(
  () => navQuery.isFetching.value || pagesQuery.isFetching.value,
)
function retryLoad() {
  if (navQuery.isLoadingError.value) void navQuery.refetch()
  if (pagesQuery.isLoadingError.value) void pagesQuery.refetch()
}
const busy = computed(
  () =>
    createMutation.isPending.value ||
    updateMutation.isPending.value ||
    reorderMutation.isPending.value ||
    deleteMutation.isPending.value,
)

function handleCreate(payload: CreateNavItemInput) {
  createMutation.mutate(payload)
}

async function handleMove(index: number, delta: -1 | 1) {
  const next = index + delta
  if (next < 0 || next >= orderedItems.value.length) return
  const previous = [...orderedItems.value]
  const reordered = [...orderedItems.value]
  const [moved] = reordered.splice(index, 1)
  if (!moved) return
  reordered.splice(next, 0, moved)
  orderedItems.value = reordered
  try {
    await reorderMutation.mutateAsync(reordered.map((item) => item.id))
  } catch {
    orderedItems.value = previous
  }
}

function handleToggleActive(item: NavItem) {
  updateMutation.mutate({
    id: item.id,
    body: { isActive: !item.isActive },
  })
}

function handleRemove(item: NavItem) {
  deleteMutation.mutate(item.id)
}
</script>

<template>
  <PageCard title="Menu Portal">
    <ServiceUnavailable
      v-if="loadFailed"
      subject="Menu portal"
      message="Terjadi kesalahan saat mengambil menu dan halaman portal."
      :retry="retryLoad"
      :is-retrying="isRetrying"
    />
    <div
      v-else
      class="mx-auto w-full max-w-4xl space-y-4"
    >
      <NavigationCreateForm
        v-if="canManage"
        :published-pages="publishedPages"
        :submitting="createMutation.isPending.value"
        @create="handleCreate"
      />

      <NavigationOrderList
        :items="orderedItems"
        :pages="pages"
        :can-manage="canManage"
        :busy="busy"
        @move="(index, delta) => void handleMove(index, delta)"
        @toggle-active="handleToggleActive"
        @remove="handleRemove"
      />
    </div>
  </PageCard>
</template>
