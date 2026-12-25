<script setup lang="ts">
import {
  GENDER_LABELS,
  MARITAL_STATUS_LABELS,
} from '@mts241alikhlash/web-shared/constants/labels'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import type { ProfileDetail } from '../types'
import ReadOnlyFields from './ReadOnlyFields.vue'

const props = defineProps<{ profile: ProfileDetail }>()

const fields = computed(() => {
  const { profile } = props
  return [
    { label: 'Nama Lengkap', value: profile.name },
    { label: 'NIK', value: profile.nik },
    { label: 'No. Kartu Keluarga', value: profile.noKk },
    { label: 'NPWP', value: profile.npwp },
    { label: 'Tempat Lahir', value: profile.birthPlace },
    { label: 'Tanggal Lahir', value: formatDate(profile.birthDate, 'long') },
    { label: 'Jenis Kelamin', value: GENDER_LABELS[profile.gender] },
    { label: 'Agama', value: profile.religion?.name },
    { label: 'Golongan Darah', value: profile.bloodType?.name },
    {
      label: 'Status Pernikahan',
      value:
        profile.maritalStatus && MARITAL_STATUS_LABELS[profile.maritalStatus],
    },
    { label: 'Email Pribadi', value: profile.email },
    { label: 'Nomor Telepon/HP', value: profile.phone },
  ]
})
</script>

<template>
  <ReadOnlyFields :fields="fields" />
</template>
