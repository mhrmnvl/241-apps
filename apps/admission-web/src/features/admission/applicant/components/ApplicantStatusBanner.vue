<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { ArrowRight, Check } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Progress } from '@mts241alikhlash/ui/progress'
import {
  Stepper,
  StepperDescription,
  StepperIndicator,
  StepperItem,
  StepperSeparator,
  StepperTitle,
} from '@mts241alikhlash/ui/stepper'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import StatusBadge from '../../shared/components/StatusBadge.vue'
import { PAYMENT_STATUS_LABELS } from '../../shared/constants'
import type { AdmissionStatus } from '../../shared/types'
import type { MyApplicationDto } from '../types'

const props = defineProps<{
  application: MyApplicationDto
}>()

const NEXT_ACTION: Record<AdmissionStatus, string> = {
  DRAFT: 'Silakan lengkapi formulir pendaftaran.',
  REVISION_NEEDED: 'Formulir perlu diperbaiki sesuai catatan panitia.',
  SUBMITTED: 'Formulir sedang diverifikasi oleh panitia.',
  VERIFIED: 'Data telah terverifikasi. Mohon menunggu hasil seleksi.',
  ACCEPTED: 'Anda dinyatakan diterima. Mohon menunggu proses daftar ulang.',
  ENROLLING: 'Data Anda sedang diproses sebagai santri baru.',
  ENROLLED: 'Pendaftaran selesai. Anda resmi terdaftar sebagai santri.',
  REJECTED: 'Pendaftaran Anda belum dapat diterima.',
}

const TIMELINE: {
  status: AdmissionStatus
  label: string
  description: string
}[] = [
  { status: 'DRAFT', label: 'Pengisian', description: 'Formulir dan berkas' },
  {
    status: 'SUBMITTED',
    label: 'Verifikasi',
    description: 'Pemeriksaan panitia',
  },
  {
    status: 'VERIFIED',
    label: 'Terverifikasi',
    description: 'Data dinyatakan sah',
  },
  { status: 'ACCEPTED', label: 'Diterima', description: 'Hasil seleksi' },
  { status: 'ENROLLED', label: 'Santri', description: 'Daftar ulang selesai' },
]

const currentStep = computed(() => {
  const status = props.application.status
  if (status === 'REVISION_NEEDED') return 1
  if (status === 'ENROLLING') return TIMELINE.length
  if (status === 'REJECTED') return 3
  return Math.max(1, TIMELINE.findIndex((s) => s.status === status) + 1)
})

const editable = computed(
  () =>
    props.application.status === 'DRAFT' ||
    props.application.status === 'REVISION_NEEDED',
)

const requiredDocs = computed(() => {
  const req = props.application.documentTypes.filter(
    (type) => type.requirement === 'REQUIRED',
  )
  const done = req.filter((type) =>
    props.application.documents.some(
      (doc) => doc.documentTypeId === type.id && doc.status !== 'REJECTED',
    ),
  ).length
  return { done, total: req.length }
})

const docProgress = computed(() =>
  requiredDocs.value.total
    ? Math.round((requiredDocs.value.done / requiredDocs.value.total) * 100)
    : 100,
)
</script>

<template>
  <Card
    gap="none"
    class="shrink-0 overflow-hidden"
  >
    <CardHeader
      standard
      class="flex flex-wrap items-start justify-between gap-3"
    >
      <div class="space-y-1">
        <CardTitle size="md">{{ application.fullName }}</CardTitle>
        <CardDescription>
          No. Pendaftaran {{ application.registrationNumber }}
          <span v-if="application.wave">· {{ application.wave.name }}</span>
        </CardDescription>
      </div>
      <StatusBadge :status="application.status" />
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <p class="text-control">{{ NEXT_ACTION[application.status] }}</p>

      <Alert
        v-if="
          application.status === 'REVISION_NEEDED' && application.revisionNote
        "
        variant="destructive"
      >
        <AlertTitle>Catatan Perbaikan Panitia</AlertTitle>
        <AlertDescription class="whitespace-pre-line">
          {{ application.revisionNote }}
        </AlertDescription>
      </Alert>

      <Alert
        v-if="application.decisionNote"
        :variant="application.status === 'REJECTED' ? 'destructive' : 'default'"
      >
        <AlertTitle>Catatan Keputusan</AlertTitle>
        <AlertDescription class="whitespace-pre-line">
          {{ application.decisionNote }}
        </AlertDescription>
      </Alert>

      <Stepper
        :model-value="currentStep"
        class="grid grid-cols-2 gap-3 sm:grid-cols-5"
      >
        <StepperItem
          v-for="(item, index) in TIMELINE"
          :key="item.status"
          :step="index + 1"
          class="flex flex-col items-start gap-1"
        >
          <StepperIndicator>
            <Check
              v-if="index + 1 < currentStep"
              class="size-4"
            />
            <span v-else>{{ index + 1 }}</span>
          </StepperIndicator>
          <StepperTitle>{{ item.label }}</StepperTitle>
          <StepperDescription>{{ item.description }}</StepperDescription>
          <StepperSeparator v-if="index < TIMELINE.length - 1" />
        </StepperItem>
      </Stepper>

      <div class="grid gap-4 sm:grid-cols-2">
        <div class="space-y-2 rounded-md border p-3 text-control">
          <div class="flex items-center justify-between">
            <span class="font-medium">Berkas Wajib</span>
            <span class="text-muted-foreground">
              {{ requiredDocs.done }} / {{ requiredDocs.total }}
            </span>
          </div>
          <Progress :model-value="docProgress" />
        </div>

        <div class="space-y-1 rounded-md border p-3 text-control">
          <p class="font-medium">Pembayaran</p>
          <p class="text-muted-foreground">
            {{
              application.payment
                ? PAYMENT_STATUS_LABELS[application.payment.status]
                : 'Belum Bayar'
            }}
            <span v-if="application.wave">
              · {{ formatRupiah(application.wave.registrationFee) }}
            </span>
          </p>
        </div>
      </div>

      <div class="flex flex-wrap gap-2">
        <Button as-child>
          <RouterLink to="/registration/form">
            {{ editable ? 'Lengkapi Formulir' : 'Lihat Formulir' }}
            <ArrowRight class="size-4" />
          </RouterLink>
        </Button>
        <Button
          v-if="
            application.status === 'SUBMITTED' &&
            application.payment?.status !== 'VERIFIED'
          "
          variant="outline"
          as-child
        >
          <RouterLink to="/registration/form?step=payment">
            Unggah Bukti Pembayaran
          </RouterLink>
        </Button>
      </div>
    </CardContent>
  </Card>
</template>
