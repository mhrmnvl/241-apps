<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { presentValue } from '@/shared/format'
import DetailItem from '../../shared/components/DetailItem.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { PARENT_RELATION_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { ApplicationReviewDto } from '../types'

defineProps<{
  parents: ApplicationReviewDto['parents']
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
      <CardTitle size="md">Orang Tua / Wali</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <p
        v-if="parents.length === 0"
        class="text-control text-muted-foreground"
      >
        Data orang tua belum diisi.
      </p>
      <div
        v-for="parent in parents"
        :key="parent.id"
        class="space-y-3 border-b pb-4 last:border-b-0 last:pb-0"
      >
        <div class="flex items-center gap-2">
          <p class="font-medium">
            {{ PARENT_RELATION_LABELS[parent.relation] }}
          </p>
          <Badge
            v-if="parent.isPrimary"
            variant="secondary"
          >
            Wali Utama
          </Badge>
        </div>
        <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
          <DetailItem
            label="Nama"
            :value="presentValue(parent.name)"
          />
          <DetailItem
            label="NIK"
            :value="presentValue(parent.nik)"
          />
          <DetailItem
            label="Status Hidup"
            :value="
              optionName(
                formOptions.data.value?.parentLifeStatuses,
                parent.lifeStatusId,
              )
            "
          />
          <DetailItem
            label="Tempat, Tanggal Lahir"
            :value="
              parent.birthPlace && parent.birthDate
                ? `${parent.birthPlace}, ${formatDate(parent.birthDate, 'long')}`
                : 'Belum diisi'
            "
          />
          <DetailItem
            label="No. HP"
            :value="presentValue(parent.phone)"
          />
          <DetailItem
            label="Pendidikan"
            :value="
              parent.education?.name ??
              optionName(formOptions.data.value?.educations, parent.educationId)
            "
          />
          <DetailItem
            label="Pekerjaan"
            :value="
              parent.occupation?.name ??
              optionName(
                formOptions.data.value?.occupations,
                parent.occupationId,
              )
            "
          />
          <DetailItem
            label="Penghasilan"
            :value="
              optionName(
                formOptions.data.value?.incomeRanges,
                parent.incomeRangeId,
              )
            "
          />
        </div>
      </div>
    </CardContent>
  </Card>
</template>
