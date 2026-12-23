<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { Lock, Plus } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { EmployeeRef } from '@/features/counseling/references/types'
import {
  useCaseSessionMutations,
  useCaseSessionsQuery,
} from '../composables/useCaseSessions'
import type {
  CounselingSession,
  CreateSessionInput,
  UpdateSessionInput,
} from '../types'
import CaseSessionCard from './CaseSessionCard.vue'
import SessionFormDialog from './SessionFormDialog.vue'

const props = defineProps<{
  caseId: string
  employees: readonly EmployeeRef[]
}>()

const { hasPermission } = useAuthSession()
const canReadSensitive = computed(() =>
  hasPermission('counseling-sessions.read-sensitive'),
)
const canManage = computed(() => hasPermission('counseling-sessions.manage'))

const {
  data: sessions,
  isPending,
  isError,
  refetch,
} = useCaseSessionsQuery(() => props.caseId, canReadSensitive)

const { createMutation, updateMutation, deleteMutation } =
  useCaseSessionMutations(() => props.caseId)

const dialogOpen = ref(false)
const editing = ref<CounselingSession | null>(null)
const formError = ref<string | null>(null)

function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(session: CounselingSession) {
  editing.value = session
  formError.value = null
  dialogOpen.value = true
}

async function handleCreate(payload: CreateSessionInput) {
  formError.value = null
  try {
    await createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (err: unknown) {
    formError.value = readServiceError(
      err,
      'Gagal menambahkan catatan sesi konseling.',
    )
  }
}

async function handleUpdate(payload: {
  sessionId: string
  data: UpdateSessionInput
}) {
  formError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (err: unknown) {
    formError.value = readServiceError(
      err,
      'Gagal memperbarui catatan sesi konseling.',
    )
  }
}
</script>

<template>
  <Card
    v-if="canReadSensitive"
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">
        Catatan Sesi BK ({{ sessions?.length ?? 0 }})
      </CardTitle>
      <Button
        v-if="canManage"
        type="button"
        size="sm"
        data-testid="add-session-button"
        @click="openCreate"
      >
        <Plus aria-hidden="true" />
        Tambah Sesi
      </Button>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <Alert>
        <Lock
          class="size-4"
          aria-hidden="true"
        />
        <AlertTitle>Dokumen Rahasia Konseling</AlertTitle>
        <AlertDescription>
          Catatan sesi hanya tampil bagi pemegang izin sensitif BK dan tidak
          dibagikan ke ringkasan non-BK.
        </AlertDescription>
      </Alert>

      <Alert
        v-if="isError"
        variant="destructive"
        role="alert"
      >
        <AlertTitle>Gagal memuat catatan sesi BK</AlertTitle>
        <AlertDescription class="flex items-center justify-between gap-2">
          <span>Catatan sesi konseling tidak dapat diambil.</span>
          <Button
            type="button"
            variant="outline"
            @click="() => void refetch()"
          >
            Muat Ulang
          </Button>
        </AlertDescription>
      </Alert>

      <div
        v-else-if="isPending"
        class="space-y-3"
      >
        <Skeleton class="h-28 w-full rounded-md" />
        <Skeleton class="h-28 w-full rounded-md" />
      </div>

      <Empty v-else-if="!sessions || sessions.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Lock aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada catatan sesi BK</EmptyTitle>
          <EmptyDescription>
            Tambahkan catatan sesi konseling untuk mendokumentasikan asesmen dan
            tindak lanjut kasus.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <div
        v-else
        class="space-y-3"
      >
        <CaseSessionCard
          v-for="item in sessions"
          :key="item.id"
          :session="item"
          :can-manage="canManage"
          :deleting="deleteMutation.isPending.value"
          @edit="openEdit"
          @delete="deleteMutation.mutate($event)"
        />
      </div>
    </CardContent>

    <SessionFormDialog
      v-if="canManage"
      v-model:open="dialogOpen"
      :editing="editing"
      :employees="employees"
      :submitting="
        createMutation.isPending.value || updateMutation.isPending.value
      "
      :error-message="formError"
      @create="handleCreate"
      @update="handleUpdate"
    />
  </Card>
</template>
