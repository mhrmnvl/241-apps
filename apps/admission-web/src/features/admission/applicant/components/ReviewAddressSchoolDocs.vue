<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { presentValue } from '@/shared/format'
import DetailItem from '../../shared/components/DetailItem.vue'
import {
  DOCUMENT_STATUS_LABELS,
  PAYMENT_STATUS_LABELS,
} from '../../shared/constants'
import type { AddressForm, FormApplicationRecord, SchoolForm } from '../types'

const props = defineProps<{
  address: AddressForm
  school: SchoolForm
  application: FormApplicationRecord
}>()

function docStatusLabel(typeId: string): string {
  const doc = props.application.documents.find(
    (item) => item.documentTypeId === typeId,
  )
  return doc?.file ? DOCUMENT_STATUS_LABELS[doc.status] : 'Belum diunggah'
}
</script>

<template>
  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle size="md">Alamat & Sekolah Asal</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="grid gap-3 sm:grid-cols-2"
    >
      <DetailItem
        label="Alamat"
        :value="presentValue(address.street)"
      />
      <DetailItem
        label="RT / RW"
        :value="
          address.rt && address.rw
            ? `RT ${address.rt} / RW ${address.rw}`
            : 'Belum diisi'
        "
      />
      <DetailItem
        label="Kode Pos"
        :value="presentValue(address.postalCode)"
      />
      <DetailItem
        label="Sekolah Asal"
        :value="presentValue(school.previousSchoolName)"
      />
      <DetailItem
        label="NPSN"
        :value="presentValue(school.previousSchoolNpsn)"
      />
      <DetailItem
        label="Tahun Lulus"
        :value="presentValue(school.graduationYear)"
      />
    </CardContent>
  </Card>

  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle size="md">Berkas & Pembayaran</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2 text-control"
    >
      <div
        v-for="docType in application.documentTypes"
        :key="docType.id"
        class="flex items-center justify-between gap-2 border-b pb-2 last:border-b-0"
      >
        <span>
          {{ docType.name
          }}{{
            docType.requirement === 'REQUIRED'
              ? ' (wajib)'
              : docType.requirement === 'LATER'
                ? ' (susulan)'
                : ''
          }}
        </span>
        <span class="text-muted-foreground">
          {{ docStatusLabel(docType.id) }}
        </span>
      </div>
      <div class="flex items-center justify-between gap-2 pt-2">
        <span class="font-medium">Status Pembayaran</span>
        <span>
          {{
            application.payment
              ? PAYMENT_STATUS_LABELS[application.payment.status]
              : 'Belum Bayar'
          }}
        </span>
      </div>
    </CardContent>
  </Card>
</template>
