<script setup lang="ts">
import { GENDER_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { presentValue } from '@/shared/format'
import DetailItem from '../../shared/components/DetailItem.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import type { ApplicationReviewDto } from '../types'

defineProps<{
  application: ApplicationReviewDto
}>()

const formOptions = useFormOptions()

function optionName(
  list: { id: string; name: string }[] | undefined,
  id?: string | null,
): string {
  if (!id) return 'Belum diisi'
  return list?.find((item) => item.id === id)?.name ?? 'Belum diisi'
}
</script>

<template>
  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle size="md">Data Diri</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
    >
      <DetailItem
        label="Nama Lengkap"
        :value="presentValue(application.fullName)"
      />
      <DetailItem
        label="Nama Panggilan"
        :value="presentValue(application.nickname)"
      />
      <DetailItem
        label="Jenis Kelamin"
        :value="
          application.gender ? GENDER_LABELS[application.gender] : 'Belum diisi'
        "
      />
      <DetailItem
        label="Tempat, Tanggal Lahir"
        :value="
          application.birthPlace && application.birthDate
            ? `${application.birthPlace}, ${formatDate(application.birthDate, 'long')}`
            : 'Belum diisi'
        "
      />
      <DetailItem
        label="NIK"
        :value="presentValue(application.nik)"
      />
      <DetailItem
        label="NISN"
        :value="presentValue(application.nisn)"
      />
      <DetailItem
        label="NIS"
        :value="presentValue(application.nis)"
      />
      <DetailItem
        label="Agama"
        :value="
          application.religion?.name ??
          optionName(formOptions.data.value?.religions, application.religionId)
        "
      />
      <DetailItem
        label="No. HP"
        :value="presentValue(application.phone)"
      />
      <DetailItem
        label="Email"
        :value="presentValue(application.email ?? application.user?.username)"
      />
      <DetailItem
        label="Anak ke- / Saudara"
        :value="
          application.childOrder != null
            ? `${application.childOrder} / ${application.siblingCount ?? '-'}`
            : 'Belum diisi'
        "
      />
      <DetailItem
        label="Pembiayaan"
        :value="
          optionName(
            formOptions.data.value?.financingSources,
            application.financingSourceId,
          )
        "
      />
    </CardContent>
  </Card>
</template>
