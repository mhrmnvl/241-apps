<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { TriangleAlert } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import ApplicationTimelineCard from '../../shared/components/ApplicationTimelineCard.vue'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import { useFilePreview } from '../../shared/composables/useFilePreview'
import ApplicationActionDialogs from '../components/ApplicationActionDialogs.vue'
import ApplicationDetailHeader from '../components/ApplicationDetailHeader.vue'
import ApplicationDetailTabs from '../components/ApplicationDetailTabs.vue'
import { useApplicationDetail } from '../composables/useApplicationDetail'
import type { ApplicationDialogKind } from '../types'

const route = useRoute()
const { can } = useRoleGuard()
const preview = useFilePreview()
const applicationId = computed(() => String(route.params.id ?? ''))

const {
  detailQuery,
  acting,
  verifyDoc,
  verifyPayment,
  requestRevision,
  verifyApplication,
  accept,
  reject,
  enroll,
} = useApplicationDetail(applicationId)

const application = computed(() => detailQuery.data.value ?? null)
const canEditForm = computed(() => can('admissions.create'))
const canVerifyPayment = computed(() => can('admission-payments.verify'))
const canReviewDocs = computed(() => can('admission-documents.verify'))
const canDecide = computed(() => can('admission-decisions.decide'))
const canEnroll = computed(() => can('admission-enrollments.process'))
const canAddPayment = computed(
  () =>
    can('admission-payments.create') &&
    application.value?.payment?.status !== 'VERIFIED' &&
    ['DRAFT', 'SUBMITTED', 'REVISION_NEEDED'].includes(
      application.value?.status ?? '',
    ),
)

const activeTab = ref('personal')
const dialogKind = ref<ApplicationDialogKind>(null)
const dialogDocId = ref<string | null>(null)

const loadError = computed(() =>
  detailQuery.isError.value
    ? readServiceError(
        detailQuery.error.value,
        'Gagal memuat detail pendaftar.',
      )
    : null,
)

async function handleConfirmNote(note: string): Promise<void> {
  const kind = dialogKind.value
  if (kind === 'revision') await requestRevision(note)
  else if (kind === 'accept') await accept(note || undefined)
  else if (kind === 'reject') await reject(note)
  else if (kind === 'reject-doc' && dialogDocId.value) {
    await verifyDoc(dialogDocId.value, 'REJECTED', note)
  } else if (kind === 'reject-payment') {
    await verifyPayment('REJECTED', note)
  }
  dialogKind.value = null
  dialogDocId.value = null
}

async function handleConfirmEnroll(payload: {
  nis?: string
  nisn?: string
}): Promise<void> {
  await enroll({
    nis: payload.nis ?? null,
    nisn: payload.nisn ?? null,
  })
  dialogKind.value = null
}

useBreadcrumbs(() => {
  const name = application.value?.fullName
  if (!name) return null
  return [
    { title: 'Admin PPDB', href: '/admin' },
    { title: 'Pendaftar', href: '/admin/applicants' },
    { title: name },
  ]
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <ApplicationDetailHeader
        v-if="application"
        :application="application"
        :can-edit-form="canEditForm"
        :can-add-payment="canAddPayment"
        :can-review-docs="canReviewDocs"
        :can-decide="canDecide"
        :can-enroll="canEnroll"
        :acting="acting"
        @verify="verifyApplication()"
        @request-revision="dialogKind = 'revision'"
        @accept="dialogKind = 'accept'"
        @reject="dialogKind = 'reject'"
        @enroll="dialogKind = 'enroll'"
      />
      <CardHeader
        v-else
        standard
      >
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            label="Kembali"
            to="/admin/applicants"
          />
          <CardTitle size="lg">Detail Pendaftar</CardTitle>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <template v-if="detailQuery.isLoading.value">
          <Skeleton class="h-20 w-full shrink-0" />
          <Skeleton class="h-64 w-full shrink-0" />
        </template>

        <AdmissionLoadError
          v-else-if="loadError"
          :message="loadError"
          @retry="detailQuery.refetch()"
        />

        <template v-else-if="application">
          <Alert
            v-if="application.duplicateNikCount > 1"
            variant="destructive"
            class="shrink-0"
          >
            <TriangleAlert class="size-4" />
            <AlertTitle>Peringatan NIK ganda</AlertTitle>
            <AlertDescription>
              NIK {{ application.nik }} tercatat pada
              {{ application.duplicateNikCount }} pendaftaran aktif.
            </AlertDescription>
          </Alert>

          <ApplicationTimelineCard
            :application="application"
            class="shrink-0"
          />

          <ApplicationDetailTabs
            v-model="activeTab"
            :application="application"
            :can-review-docs="canReviewDocs"
            :can-verify-payment="canVerifyPayment"
            :acting="acting"
            @preview="preview.show"
            @approve-doc="verifyDoc($event, 'APPROVED')"
            @reject-doc="
              (docId) => ((dialogDocId = docId), (dialogKind = 'reject-doc'))
            "
            @approve-payment="verifyPayment('VERIFIED')"
            @reject-payment="dialogKind = 'reject-payment'"
          />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ApplicationActionDialogs
      v-if="application"
      :kind="dialogKind"
      :acting="acting"
      :initial-nis="application.nis"
      :initial-nisn="application.nisn"
      @close="dialogKind = null"
      @confirm-note="handleConfirmNote"
      @confirm-enroll="handleConfirmEnroll"
    />

    <FilePreviewDialog
      v-model:open="preview.open.value"
      :file="preview.file.value"
    />
  </div>
</template>
