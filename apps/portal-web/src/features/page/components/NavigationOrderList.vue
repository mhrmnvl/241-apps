<script setup lang="ts">
import { ref } from 'vue'
import { ChevronDown, ChevronUp, GripVertical, Trash2 } from '@lucide/vue'
import { TooltipButton } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Switch } from '@mts241alikhlash/ui/switch'
import type { NavItem, PortalPage } from '../types'

const props = defineProps<{
  items: NavItem[]
  pages: PortalPage[]
  canManage: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  move: [index: number, delta: -1 | 1]
  toggleActive: [item: NavItem]
  remove: [item: NavItem]
}>()

const pendingDelete = ref<NavItem | null>(null)

function describeTarget(item: NavItem): string {
  if (item.externalUrl) return item.externalUrl
  if (item.routeKey) return `Daftar ${item.routeKey}`
  const page = props.pages.find((candidate) => candidate.id === item.pageId)
  return page ? `/${page.slug}` : 'Halaman tidak ditemukan'
}

function confirmDelete() {
  if (!pendingDelete.value) return
  emit('remove', pendingDelete.value)
  pendingDelete.value = null
}
</script>

<template>
  <div
    v-if="items.length === 0"
    class="rounded-md border border-dashed p-6 text-center text-sm text-muted-foreground"
  >
    Belum ada menu portal. Tambahkan menu pertama di atas.
  </div>

  <div
    v-else
    class="divide-y rounded-md border"
  >
    <div
      v-for="(item, index) in items"
      :key="item.id"
      class="flex flex-wrap items-center gap-3 p-3"
    >
      <GripVertical class="size-4 text-muted-foreground" />

      <div class="min-w-0 flex-1">
        <p
          data-testid="nav-item-label"
          class="truncate font-medium"
        >
          {{ item.label }}
        </p>
        <p class="truncate text-xs text-muted-foreground">
          {{ describeTarget(item) }}
        </p>
      </div>

      <div class="flex items-center gap-2">
        <Switch
          :model-value="item.isActive"
          :disabled="!canManage || busy"
          aria-label="Aktifkan menu"
          @update:model-value="emit('toggleActive', item)"
        />
        <TooltipButton
          v-if="canManage"
          label="Naikkan"
          type="button"
          variant="outline"
          size="icon"
          :data-testid="`nav-move-up-${item.id}`"
          :disabled="busy || index === 0"
          @click="emit('move', index, -1)"
        >
          <ChevronUp class="size-4" />
        </TooltipButton>
        <TooltipButton
          v-if="canManage"
          label="Turunkan"
          type="button"
          variant="outline"
          size="icon"
          :data-testid="`nav-move-down-${item.id}`"
          :disabled="busy || index === items.length - 1"
          @click="emit('move', index, 1)"
        >
          <ChevronDown class="size-4" />
        </TooltipButton>
        <TooltipButton
          v-if="canManage"
          label="Hapus menu"
          type="button"
          variant="outline"
          size="icon"
          :disabled="busy"
          @click="pendingDelete = item"
        >
          <Trash2 class="size-4 text-destructive" />
        </TooltipButton>
      </div>
    </div>
  </div>

  <AlertDialog
    :open="Boolean(pendingDelete)"
    @update:open="!$event && (pendingDelete = null)"
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>
          Hapus menu "{{ pendingDelete?.label }}"?
        </AlertDialogTitle>
        <AlertDialogDescription>
          Tautan ini akan dihapus dari navigasi portal publik.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel @click="pendingDelete = null">
          Batal
        </AlertDialogCancel>
        <AlertDialogAction @click="confirmDelete">Hapus</AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
