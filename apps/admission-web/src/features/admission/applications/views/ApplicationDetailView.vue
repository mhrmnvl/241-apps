<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
import ApplicationTimelineCard from '../../shared/components/ApplicationTimelineCard.vue'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import { useFilePreview } from '../../shared/composables/useFilePreview'
import ApplicationAchievementsCard from '../components/ApplicationAchievementsCard.vue'
import ApplicationActionDialogs from '../components/ApplicationActionDialogs.vue'
import ApplicationAddressSchoolCard from '../components/ApplicationAddressSchoolCard.vue'
import ApplicationDetailHeader from '../components/ApplicationDetailHeader.vue'
import ApplicationDocumentsCard from '../components/ApplicationDocumentsCard.vue'
import ApplicationParentsCard from '../components/ApplicationParentsCard.vue'
import ApplicationPaymentCard from '../components/ApplicationPaymentCard.vue'
import ApplicationPersonalCard from '../components/ApplicationPersonalCard.vue'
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
    ? extractAdmissionError(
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
    { title: 'Admin PSB', href: '/admin' },
    { title: 'Pendaftar', href: '/admin/applicants' },
    { title: name },
  ]
})
</script>

<template>
  <div
    v-if="detailQuery.isLoading.value"
    class="space-y-4 p-4 sm:p-6"
  >
    <Skeleton class="h-20 w-full" />
    <Skeleton class="h-64 w-full" />
  </div>

  <div
    v-else-if="loadError"
    role="alert"
    class="m-4 space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4 sm:m-6"
  >
    <p class="text-control text-destructive">{{ loadError }}</p>
    <Button
      variant="outline"
      size="sm"
      @click="detailQuery.refetch()"
    >
      Coba lagi
    </Button>
  </div>

  <div
    v-else-if="application"
    class="space-y-4 p-4 sm:p-6"
  >
    <ApplicationDetailHeader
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

    <ApplicationTimelineCard :application="application" />

    <Tabs v-model="activeTab">
      <TabsList class="flex-wrap">
        <TabsTrigger value="personal">Data Diri</TabsTrigger>
        <TabsTrigger value="parents">Orang Tua</TabsTrigger>
        <TabsTrigger value="address">Alamat & Sekolah</TabsTrigger>
        <TabsTrigger value="achievements">Prestasi</TabsTrigger>
        <TabsTrigger value="documents">Berkas</TabsTrigger>
        <TabsTrigger value="payment">Pembayaran</TabsTrigger>
      </TabsList>

      <TabsContent value="personal">
        <ApplicationPersonalCard :application="application" />
      </TabsContent>
      <TabsContent value="parents">
        <ApplicationParentsCard :parents="application.parents" />
      </TabsContent>
      <TabsContent value="address">
        <ApplicationAddressSchoolCard :application="application" />
      </TabsContent>
      <TabsContent value="achievements">
        <ApplicationAchievementsCard
          :achievements="application.achievements"
          :scholarships="application.scholarships"
          @preview="preview.show"
        />
      </TabsContent>
      <TabsContent value="documents">
        <ApplicationDocumentsCard
          :application="application"
          :can-review-docs="canReviewDocs"
          :acting="acting"
          @preview="preview.show"
          @approve-doc="verifyDoc($event, 'APPROVED')"
          @reject-doc="
            (docId) => {
              dialogDocId = docId
              dialogKind = 'reject-doc'
            }
          "
        />
      </TabsContent>
      <TabsContent value="payment">
        <ApplicationPaymentCard
          :payment="application.payment"
          :can-verify-payment="canVerifyPayment"
          :acting="acting"
          @preview="preview.show"
          @approve="verifyPayment('VERIFIED')"
          @reject="dialogKind = 'reject-payment'"
        />
      </TabsContent>
    </Tabs>

    <ApplicationActionDialogs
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
