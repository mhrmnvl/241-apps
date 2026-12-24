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
import { PARENT_RELATION_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { ParentForm, PersonalForm } from '../types'

defineProps<{
  personal: PersonalForm
  parents: ParentForm[]
}>()

const formOptions = useFormOptions()

function optionName(
  list: { id: string; name: string }[] | undefined,
  id: string,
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
      class="grid gap-3 sm:grid-cols-2"
    >
      <DetailItem
        label="Nama Lengkap"
        :value="presentValue(personal.fullName)"
      />
      <DetailItem
        label="Nama Panggilan"
        :value="presentValue(personal.nickname)"
      />
      <DetailItem
        label="Jenis Kelamin"
        :value="GENDER_LABELS[personal.gender] ?? 'Belum diisi'"
      />
      <DetailItem
        label="Tempat, Tanggal Lahir"
        :value="
          personal.birthPlace && personal.birthDate
            ? `${personal.birthPlace}, ${formatDate(personal.birthDate, 'long')}`
            : 'Belum diisi'
        "
      />
      <DetailItem
        label="NIK"
        :value="presentValue(personal.nik)"
      />
      <DetailItem
        label="NISN"
        :value="presentValue(personal.nisn)"
      />
      <DetailItem
        label="Agama"
        :value="
          optionName(formOptions.data.value?.religions, personal.religionId)
        "
      />
      <DetailItem
        label="No. HP"
        :value="presentValue(personal.phone)"
      />
      <DetailItem
        label="Pembiayaan"
        :value="
          optionName(
            formOptions.data.value?.financingSources,
            personal.financingSourceId,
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
      <CardTitle size="md">Orang Tua / Wali</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <div
        v-for="parent in parents"
        :key="parent.relation"
        class="space-y-2 border-b pb-3 last:border-b-0 last:pb-0"
      >
        <p class="font-medium">
          {{ PARENT_RELATION_LABELS[parent.relation] }}
          <span
            v-if="parent.isPrimary"
            class="text-xs text-muted-foreground"
          >
            (Wali Utama)
          </span>
        </p>
        <div class="grid gap-3 sm:grid-cols-2">
          <DetailItem
            label="Nama"
            :value="presentValue(parent.name)"
          />
          <DetailItem
            label="NIK"
            :value="presentValue(parent.nik)"
          />
          <DetailItem
            label="No. HP"
            :value="presentValue(parent.phone)"
          />
          <DetailItem
            label="Pekerjaan"
            :value="
              optionName(
                formOptions.data.value?.occupations,
                parent.occupationId,
              )
            "
          />
        </div>
      </div>
    </CardContent>
  </Card>
</template>
