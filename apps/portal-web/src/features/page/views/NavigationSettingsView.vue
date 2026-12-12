<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
const busy = computed(
  () =>
    createMutation.isPending.value ||
    updateMutation.isPending.value ||
    reorderMutation.isPending.value ||
    deleteMutation.isPending.value,
)

async function handleCreate(payload: CreateNavItemInput) {
  await createMutation.mutateAsync(payload)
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

async function handleToggleActive(item: NavItem) {
  await updateMutation.mutateAsync({
    id: item.id,
    body: { isActive: !item.isActive },
  })
}

async function handleRemove(item: NavItem) {
  await deleteMutation.mutateAsync(item.id)
}
</script>

<template>
  <div class="mx-auto w-full max-w-4xl">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Menu Portal</CardTitle>
      </CardHeader>
      <CardContent class="space-y-4 px-4 py-4">
        <NavigationCreateForm
          v-if="canManage"
          :published-pages="publishedPages"
          :submitting="createMutation.isPending.value"
          @create="(payload) => void handleCreate(payload)"
        />

        <NavigationOrderList
          :items="orderedItems"
          :pages="pages"
          :can-manage="canManage"
          :busy="busy"
          @move="(index, delta) => void handleMove(index, delta)"
          @toggle-active="(item) => void handleToggleActive(item)"
          @remove="(item) => void handleRemove(item)"
        />
      </CardContent>
    </Card>
  </div>
</template>
