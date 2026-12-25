<script setup lang="ts">
import { ActionTrail, ConfirmDialog } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { ref } from 'vue'
import { ClipboardList, Plus } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import {
  DISPOSITION_STATUS_LABELS,
  DISPOSITION_STATUS_VARIANTS,
} from '../schemas/incomingSchemas'
import type { IncomingLetterDisposition } from '../types'

withDefaults(
  defineProps<{
    dispositions: IncomingLetterDisposition[]
    canManage: boolean
    deletingId?: string | null
  }>(),
  {
    deletingId: null,
  },
)

const emit = defineEmits<{
  add: []
  edit: [disposition: IncomingLetterDisposition]
  'update-status': [disposition: IncomingLetterDisposition]
  delete: [disposition: IncomingLetterDisposition]
}>()

const deleteTarget = ref<IncomingLetterDisposition | null>(null)

function confirmDelete(): void {
  if (!deleteTarget.value) return
  const target = deleteTarget.value
  deleteTarget.value = null
  emit('delete', target)
}
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
    data-testid="disposition-panel"
  >
    <CardHeader standard>
      <CardTitle size="md">Disposisi</CardTitle>
      <Button
        v-if="canManage"
        type="button"
        data-testid="add-disposition-button"
        @click="emit('add')"
      >
        <Plus aria-hidden="true" />
        Tambah Disposisi
      </Button>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <Empty v-if="dispositions.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <ClipboardList aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada disposisi</EmptyTitle>
          <EmptyDescription>
            Disposisi bersifat opsional. Tambahkan disposisi jika surat masuk
            ini perlu ditindaklanjuti oleh pegawai terkait.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <div
        v-else
        class="space-y-3"
      >
        <div
          v-for="item in dispositions"
          :key="item.id"
          :data-testid="`disposition-item-${item.id}`"
          class="space-y-2 rounded-md border p-3"
        >
          <div class="flex flex-wrap items-start justify-between gap-2">
            <div class="min-w-0">
              <p class="text-control font-medium text-foreground">
                {{ item.assigneeNameSnapshot }}
              </p>
              <p
                v-if="item.assigneePositionSnapshot"
                class="text-control text-muted-foreground"
              >
                {{ item.assigneePositionSnapshot }}
              </p>
            </div>
            <Badge :variant="DISPOSITION_STATUS_VARIANTS[item.status]">
              {{ DISPOSITION_STATUS_LABELS[item.status] }}
            </Badge>
          </div>

          <p class="whitespace-pre-line text-control text-foreground">
            {{ item.instruction }}
          </p>

          <div
            v-if="item.dueDate || item.completedAt"
            class="flex flex-wrap items-center gap-x-4 gap-y-1 text-control text-muted-foreground"
          >
            <span v-if="item.dueDate">
              Tenggat: {{ formatDate(item.dueDate, 'long') }}
            </span>
            <span v-if="item.completedAt">
              Selesai: {{ formatDate(item.completedAt, 'long') }}
            </span>
          </div>

          <ActionTrail
            :actions="[['Diberikan', item.assignedByName, item.createdAt]]"
          />

          <div
            v-if="item.completionNote"
            class="rounded-md bg-muted/40 px-3 py-2 text-control"
          >
            <span class="font-medium text-muted-foreground"
              >Catatan Tindak Lanjut:
            </span>
            <span class="whitespace-pre-line text-foreground">{{
              item.completionNote
            }}</span>
          </div>

          <div
            v-if="canManage"
            class="flex flex-wrap items-center gap-2 pt-1"
          >
            <Button
              type="button"
              variant="outline"
              size="xs"
              :data-testid="`disposition-status-button-${item.id}`"
              @click="emit('update-status', item)"
            >
              Ubah Status
            </Button>
            <Button
              type="button"
              variant="outline"
              size="xs"
              :data-testid="`disposition-edit-button-${item.id}`"
              @click="emit('edit', item)"
            >
              Ubah
            </Button>
            <Button
              type="button"
              variant="outline"
              size="xs"
              class="text-destructive"
              :disabled="deletingId === item.id"
              :data-testid="`disposition-delete-button-${item.id}`"
              @click="deleteTarget = item"
            >
              Hapus
            </Button>
          </div>
        </div>
      </div>
    </CardContent>

    <ConfirmDialog
      :open="Boolean(deleteTarget)"
      title="Hapus Disposisi?"
      :description="`Disposisi untuk ${deleteTarget?.assigneeNameSnapshot ?? ''} akan dihapus dan tidak dapat dipulihkan.`"
      confirm-label="Hapus"
      destructive
      data-testid="confirm-delete-disposition"
      @update:open="(val: boolean) => !val && (deleteTarget = null)"
      @confirm="confirmDelete"
    />
  </Card>
</template>
