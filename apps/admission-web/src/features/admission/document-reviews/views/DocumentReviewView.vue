<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { errorStatus } from '@/shared/error'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import { useFilePreview } from '../../shared/composables/useFilePreview'
import DocumentReviewDialogs from '../components/DocumentReviewDialogs.vue'
import DocumentReviewPreviewPane from '../components/DocumentReviewPreviewPane.vue'
import DocumentReviewSendBar from '../components/DocumentReviewSendBar.vue'
import DocumentReviewSlotList from '../components/DocumentReviewSlotList.vue'
import { useDocumentReviewDetail } from '../composables/useDocumentReviewDetail'
import type { ReviewDocumentSlotDto } from '../types'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()
const preview = useFilePreview()

const applicationId = computed(() => String(route.params.applicationId))
const { detailQuery, acting, decide, send } =
  useDocumentReviewDetail(applicationId)

const review = computed(() => detailQuery.data.value ?? null)
const activeSlotId = ref<string | null>(null)
const rejectSlot = ref<ReviewDocumentSlotDto | null>(null)
const sendOpen = ref(false)
const noteOpen = ref(false)

const editable = computed(
  () => can('admission-documents.verify') && review.value?.readOnly === false,
)

const undecided = computed(
  () =>
    review.value?.slots.filter((slot) =>
      slot.document ? slot.document.status === 'PENDING' : slot.isRequired,
    ).length ?? 0,
)

const rejected = computed(
  () =>
    review.value?.slots.filter((slot) => slot.document?.status === 'REJECTED')
      .length ?? 0,
)

const canSend = computed(() => editable.value && undecided.value === 0)

const activeSlot = computed<ReviewDocumentSlotDto | null>(() => {
  const slots = review.value?.slots
  if (!slots?.length) return null
  if (activeSlotId.value) {
    const found = slots.find(
      (slot) => slot.documentTypeId === activeSlotId.value,
    )
    if (found) return found
  }
  return slots.find((slot) => slot.document !== null) ?? slots[0] ?? null
})

const isNotFound = computed(
  () =>
    detailQuery.isError.value && errorStatus(detailQuery.error.value) === 404,
)

const loadError = computed(() =>
  detailQuery.isError.value
    ? readServiceError(
        detailQuery.error.value,
        'Gagal memuat berkas pendaftar.',
      )
    : null,
)

useBreadcrumbs(() => {
  const name = review.value?.applicantName
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})

async function handleApprove(slot: ReviewDocumentSlotDto): Promise<void> {
  if (!slot.document) return
  await decide(slot.document.id, 'APPROVED')
}

async function handleConfirmReject(note: string): Promise<void> {
  const docId = rejectSlot.value?.document?.id
  if (!docId) return
  const ok = await decide(docId, 'REJECTED', note)
  if (ok) rejectSlot.value = null
}

async function handleConfirmSend(): Promise<void> {
  const ok = await send()
  if (ok) {
    sendOpen.value = false
    await router.push('/admin/document-reviews')
  }
}

async function handleConfirmNote(dataNote: string): Promise<void> {
  const ok = await send(dataNote)
  if (ok) {
    noteOpen.value = false
    await router.push('/admin/document-reviews')
  }
}

function handleOpenFile(slot: ReviewDocumentSlotDto): void {
  activeSlotId.value = slot.documentTypeId
  if (slot.document?.file) preview.show(slot.document.file)
}
</script>

<template>
  <PageCard
    title="Periksa Berkas"
    back-label="Kembali ke Verifikasi Berkas"
    @back="router.push('/admin/document-reviews')"
  >
    <p
      v-if="detailQuery.isLoading.value"
      class="text-control text-muted-foreground"
    >
      Memuat berkas pendaftar…
    </p>

    <ServiceUnavailable
      v-else-if="loadError"
      :message="isNotFound ? 'Pendaftar tidak ditemukan.' : loadError"
      :retry="isNotFound ? undefined : () => void detailQuery.refetch()"
      :is-retrying="detailQuery.isFetching.value"
    />

    <template v-else-if="review">
      <div
        class="grid shrink-0 grid-cols-1 items-stretch gap-4 lg:grid-cols-12"
      >
        <DocumentReviewSlotList
          :review="review"
          :active-slot-id="activeSlot?.documentTypeId ?? null"
          :editable="editable"
          :acting="acting"
          @select="activeSlotId = $event.documentTypeId"
          @open-detail="router.push(`/admin/applicants/${$event}`)"
          @open-file="handleOpenFile"
          @approve="handleApprove"
          @reject="rejectSlot = $event"
        />

        <DocumentReviewPreviewPane
          :applicant-name="review.applicantName"
          :active-slot="activeSlot"
          :editable="editable"
          :acting="acting"
          @expand="preview.show"
          @approve="handleApprove"
          @reject="rejectSlot = $event"
        />
      </div>

      <DocumentReviewSendBar
        class="shrink-0"
        :editable="editable"
        :can-send="canSend"
        :undecided="undecided"
        :rejected="rejected"
        :acting="acting"
        @open-note="noteOpen = true"
        @open-send="sendOpen = true"
      />
    </template>

    <template #dialogs>
      <DocumentReviewDialogs
        v-if="review"
        :reject-slot="rejectSlot"
        :send-open="sendOpen"
        :note-open="noteOpen"
        :rejected-count="rejected"
        :acting="acting"
        @close-reject="rejectSlot = null"
        @confirm-reject="handleConfirmReject"
        @close-send="sendOpen = false"
        @confirm-send="handleConfirmSend"
        @close-note="noteOpen = false"
        @confirm-note="handleConfirmNote"
      />
      <FilePreviewDialog
        v-model:open="preview.open.value"
        :file="preview.file.value"
      />
    </template>
  </PageCard>
</template>
