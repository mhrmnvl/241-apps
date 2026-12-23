<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Pencil } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import ActivityDocumentsCard from '../components/ActivityDocumentsCard.vue'
import ActivityFormDialog from '../components/ActivityFormDialog.vue'
import ActivityLinkedLettersCard from '../components/ActivityLinkedLettersCard.vue'
import ActivitySummaryBox from '../components/ActivitySummaryBox.vue'
import { useActivityDetail } from '../composables/useActivityDetail'
import type { UpdateActivityInput } from '../types'

const route = useRoute()
const router = useRouter()
const { hasPermission } = useAuthSession()

const canManage = computed(() => hasPermission('counseling-activities.manage'))
const canCreateLetter = computed(() =>
  hasPermission('counseling-letters.create'),
)

const activityId = computed(() => String(route.params.id ?? ''))
const {
  activity,
  isPending,
  isError,
  refetch,
  semesters,
  employees,
  updateMutation,
  uploadDocumentMutation,
  deleteDocumentMutation,
} = useActivityDetail(activityId)

useBreadcrumbs(() => [
  { title: 'Arsip Kegiatan', href: '/activities' },
  { title: activity.value?.title ?? 'Detail Kegiatan' },
])

const editOpen = ref(false)
const editError = ref<string | null>(null)

const semesterName = computed(() => {
  const sid = activity.value?.semesterId
  if (!sid) return null
  return semesters.value.find((s) => s.id === sid)?.name ?? null
})

function openEdit() {
  editError.value = null
  editOpen.value = true
}

async function handleUpdate(payload: {
  id: string
  data: UpdateActivityInput
}) {
  editError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    editOpen.value = false
  } catch (err: unknown) {
    editError.value = readServiceError(err, 'Gagal memperbarui data kegiatan.')
  }
}

function handleDeleteDocument(docId: string) {
  deleteDocumentMutation.mutate(docId)
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            label="Arsip Kegiatan"
            @click="() => void router.push('/activities')"
          />
          <CardTitle
            size="lg"
            class="truncate"
          >
            {{ activity?.title ?? 'Detail Kegiatan' }}
          </CardTitle>
        </div>

        <Button
          v-if="activity && canManage"
          type="button"
          variant="outline"
          data-testid="edit-activity-button"
          @click="openEdit"
        >
          <Pencil aria-hidden="true" />
          Ubah Kegiatan
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat detail kegiatan</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Arsip kegiatan tidak ditemukan atau gagal diambil.</span>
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
          class="space-y-4"
        >
          <Skeleton class="h-32 w-full rounded-lg" />
          <Skeleton class="h-48 w-full rounded-lg" />
        </div>

        <template v-else-if="activity">
          <ActivitySummaryBox
            :activity="activity"
            :semester-name="semesterName"
          />

          <ActivityDocumentsCard
            :documents="activity.documents"
            :can-manage="canManage"
            :uploading="uploadDocumentMutation.isPending.value"
            :deleting="deleteDocumentMutation.isPending.value"
            :upload-document="
              (input) => uploadDocumentMutation.mutateAsync(input)
            "
            @delete="handleDeleteDocument"
          />

          <ActivityLinkedLettersCard
            :activity-id="activity.id"
            :letters="activity.linkedLetters"
            :can-create-letter="canCreateLetter"
          />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ActivityFormDialog
      v-if="canManage"
      v-model:open="editOpen"
      :editing="activity"
      :semesters="semesters"
      :employees="employees"
      :submitting="updateMutation.isPending.value"
      :error-message="editError"
      @update="handleUpdate"
    />
  </div>
</template>
