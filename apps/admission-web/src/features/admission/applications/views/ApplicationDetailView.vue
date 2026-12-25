<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { TriangleAlert } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import ApplicationTimelineCard from '../../shared/components/ApplicationTimelineCard.vue'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import StatusBadge from '../../shared/components/StatusBadge.vue'
import { useFilePreview } from '../../shared/composables/useFilePreview'
import { applicationSubtitle } from '../applicationSubtitle'
import ApplicationActionDialogs from '../components/ApplicationActionDialogs.vue'
import ApplicationDetailActions from '../components/ApplicationDetailActions.vue'
import ApplicationDetailTabs from '../components/ApplicationDetailTabs.vue'
import { useApplicationDetail } from '../composables/useApplicationDetail'
import type { ApplicationDialogKind } from '../types'

const route = useRoute()
const router = useRouter()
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
const subtitle = computed(() =>
  application.value ? applicationSubtitle(application.value) : undefined,
)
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
  <PageCard
    :title="application?.fullName ?? 'Detail Pendaftar'"
    :subtitle="subtitle"
    back-label="Kembali ke daftar pendaftar"
    @back="void router.push('/admin/applicants')"
  >
    <template #badge>
      <StatusBadge
        v-if="application"
        :status="application.status"
      />
    </template>

    <template #actions>
      <ApplicationDetailActions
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
    </template>

    <template v-if="detailQuery.isLoading.value">
      <Skeleton class="h-20 w-full shrink-0" />
      <Skeleton class="h-64 w-full shrink-0" />
    </template>

    <ServiceUnavailable
      v-else-if="loadError"
      :message="loadError"
      :retry="() => void detailQuery.refetch()"
      :is-retrying="detailQuery.isFetching.value"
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

    <template #dialogs>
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
    </template>
  </PageCard>
</template>
