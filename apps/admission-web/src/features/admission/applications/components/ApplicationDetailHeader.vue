<script setup lang="ts">
import { SquarePen } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { RouterLink } from 'vue-router'
import StatusBadge from '../../shared/components/StatusBadge.vue'
import { ADMISSION_TYPE_LABELS } from '../../shared/constants'
import type { ApplicationReviewDto } from '../types'

defineProps<{
  application: ApplicationReviewDto
  canEditForm: boolean
  canAddPayment: boolean
  canReviewDocs: boolean
  canDecide: boolean
  canEnroll: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  verify: []
  requestRevision: []
  accept: []
  reject: []
  enroll: []
}>()
</script>

<template>
  <CardHeader
    standard
    class="flex-wrap"
  >
    <div class="flex min-w-0 items-center gap-3">
      <BackButton
        label="Kembali"
        to="/admin/applicants"
      />
      <div class="min-w-0">
        <div class="flex flex-wrap items-center gap-2">
          <CardTitle
            size="lg"
            class="truncate"
          >
            {{ application.fullName }}
          </CardTitle>
          <StatusBadge :status="application.status" />
        </div>
        <p class="truncate text-xs text-muted-foreground">
          {{ application.registrationNumber }}
          <span v-if="application.wave">· {{ application.wave.name }}</span>
          <span v-if="application.admissionType">
            · {{ ADMISSION_TYPE_LABELS[application.admissionType] }}
          </span>
          <span v-if="application.targetGradeLevel">
            · Tingkat {{ gradeText(String(application.targetGradeLevel)) }}
          </span>
        </p>
      </div>
    </div>

    <div class="flex flex-wrap gap-2">
      <Button
        v-if="
          canEditForm &&
          (application.status === 'DRAFT' ||
            application.status === 'REVISION_NEEDED')
        "
        variant="outline"
        size="sm"
        as-child
      >
        <RouterLink :to="`/admin/applicants/${application.id}/form`">
          <SquarePen class="size-4" />
          Isi Formulir
        </RouterLink>
      </Button>

      <Button
        v-if="canAddPayment"
        variant="outline"
        size="sm"
        as-child
      >
        <RouterLink :to="`/admin/payments/new?applicationId=${application.id}`">
          Catat Pembayaran
        </RouterLink>
      </Button>

      <Button
        v-if="canReviewDocs && application.status === 'SUBMITTED'"
        variant="outline"
        size="sm"
        :disabled="acting"
        @click="emit('requestRevision')"
      >
        Minta Revisi
      </Button>

      <Button
        v-if="canReviewDocs && application.status === 'SUBMITTED'"
        size="sm"
        :disabled="acting"
        @click="emit('verify')"
      >
        Verifikasi Data
      </Button>

      <Button
        v-if="
          canDecide &&
          (application.status === 'SUBMITTED' ||
            application.status === 'VERIFIED')
        "
        size="sm"
        :disabled="acting"
        @click="emit('accept')"
      >
        Terima
      </Button>

      <Button
        v-if="
          canDecide &&
          (application.status === 'SUBMITTED' ||
            application.status === 'VERIFIED')
        "
        variant="destructive"
        size="sm"
        :disabled="acting"
        @click="emit('reject')"
      >
        Tolak
      </Button>

      <Button
        v-if="canEnroll && application.status === 'ACCEPTED'"
        size="sm"
        :disabled="acting"
        @click="emit('enroll')"
      >
        Proses Santri
      </Button>
    </div>
  </CardHeader>
</template>
