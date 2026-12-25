<script setup lang="ts">
import { SquarePen } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { RouterLink } from 'vue-router'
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
</template>
