<script setup lang="ts">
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
  <div class="space-y-4">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="md">Alamat & Transportasi</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
      >
        <DetailItem
          label="Jalan"
          :value="presentValue(application.street)"
        />
        <DetailItem
          label="RT / RW"
          :value="
            application.rt && application.rw
              ? `RT ${application.rt} / RW ${application.rw}`
              : 'Belum diisi'
          "
        />
        <DetailItem
          label="Kode Pos"
          :value="presentValue(application.postalCode)"
        />
        <DetailItem
          label="Desa / Kecamatan"
          :value="
            [application.village, application.district]
              .filter(Boolean)
              .join(', ') || 'Belum diisi'
          "
        />
        <DetailItem
          label="Kabupaten / Provinsi"
          :value="
            [application.city, application.province]
              .filter(Boolean)
              .join(', ') || 'Belum diisi'
          "
        />
        <DetailItem
          label="Tempat Tinggal"
          :value="
            optionName(
              formOptions.data.value?.studentResidences,
              application.studentResidenceId,
            )
          "
        />
        <DetailItem
          label="Jarak & Waktu Tempuh"
          :value="`${optionName(formOptions.data.value?.travelDistances, application.travelDistanceId)} · ${optionName(formOptions.data.value?.travelTimes, application.travelTimeId)}`"
        />
        <DetailItem
          label="Transportasi"
          :value="
            optionName(
              formOptions.data.value?.transportations,
              application.transportationId,
            )
          "
        />
      </CardContent>
    </Card>

    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="md">Sekolah Asal</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
      >
        <DetailItem
          label="Nama Sekolah"
          :value="presentValue(application.previousSchoolName)"
        />
        <DetailItem
          label="NPSN"
          :value="presentValue(application.previousSchoolNpsn)"
        />
        <DetailItem
          label="Tahun Lulus"
          :value="presentValue(application.graduationYear)"
        />
        <DetailItem
          label="Alamat Sekolah"
          :value="presentValue(application.previousSchoolAddress)"
          class="sm:col-span-2 lg:col-span-3"
        />
      </CardContent>
    </Card>
  </div>
</template>
