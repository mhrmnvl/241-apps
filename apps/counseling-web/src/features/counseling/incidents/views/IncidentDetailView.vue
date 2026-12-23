<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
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
import IncidentDetailActions from '../components/IncidentDetailActions.vue'
import IncidentDetailDialogs from '../components/IncidentDetailDialogs.vue'
import IncidentEvidenceGallery from '../components/IncidentEvidenceGallery.vue'
import IncidentSummaryBox from '../components/IncidentSummaryBox.vue'
import { useIncidentDetail } from '../composables/useIncidentDetail'
import type { UpdateIncidentInput } from '../types'

const route = useRoute()
const router = useRouter()
const { hasPermission } = useAuthSession()

const canCreate = computed(() => hasPermission('counseling-incidents.create'))
const canUpdate = computed(() => hasPermission('counseling-incidents.update'))
const canDelete = computed(() => hasPermission('counseling-incidents.delete'))
const canUploadEvidence = computed(() => canCreate.value || canUpdate.value)
const canDeleteEvidence = computed(() => canUpdate.value || canDelete.value)
const canCreateLetter = computed(() =>
  hasPermission('counseling-letters.create'),
)

const incidentId = computed(() => String(route.params.id ?? ''))
const {
  incident,
  isPending,
  isError,
  refetch,
  schoolProfile,
  ethicsRules,
  updateMutation,
  uploadEvidenceMutation,
  deleteEvidenceMutation,
} = useIncidentDetail(incidentId)

useBreadcrumbs(() => [
  { title: 'Pelanggaran & Kesiangan', href: '/incidents' },
  { title: incident.value?.studentNameSnapshot ?? 'Detail Insiden' },
])

const editOpen = ref(false)
const slipDialogOpen = ref(false)
const editError = ref<string | null>(null)

async function handleUpdate(payload: {
  id: string
  data: UpdateIncidentInput
}) {
  editError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    editOpen.value = false
  } catch (err: unknown) {
    editError.value = readServiceError(
      err,
      'Gagal memperbarui catatan insiden.',
    )
  }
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
            label="Pelanggaran & Kesiangan"
            @click="() => void router.push('/incidents')"
          />
          <CardTitle
            size="lg"
            class="truncate"
          >
            {{ incident?.studentNameSnapshot ?? 'Detail Insiden' }}
          </CardTitle>
        </div>
        <IncidentDetailActions
          v-if="incident"
          :incident="incident"
          :can-update="canUpdate"
          :can-create-letter="canCreateLetter"
          @open-slip="slipDialogOpen = true"
          @open-edit="editOpen = true"
        />
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat detail insiden</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Catatan insiden tidak ditemukan atau gagal diambil.</span>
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

        <template v-else-if="incident">
          <IncidentSummaryBox :incident="incident" />

          <IncidentEvidenceGallery
            :evidences="incident.evidences"
            :can-upload="canUploadEvidence"
            :can-delete="canDeleteEvidence"
            :uploading="uploadEvidenceMutation.isPending.value"
            :deleting="deleteEvidenceMutation.isPending.value"
            :upload-evidence="
              (input) => uploadEvidenceMutation.mutateAsync(input)
            "
            @delete="deleteEvidenceMutation.mutate($event)"
          />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <IncidentDetailDialogs
      v-model:edit-open="editOpen"
      v-model:slip-open="slipDialogOpen"
      :can-update="canUpdate"
      :incident="incident"
      :ethics-rules="ethicsRules"
      :school-profile="schoolProfile"
      :submitting="updateMutation.isPending.value"
      :error-message="editError"
      @update="handleUpdate"
    />
  </div>
</template>
