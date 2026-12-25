<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { AcademicPeriodSelects } from '@mts241alikhlash/platform/period'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { semesterApi } from '../api/semesterApi'
import type { Semester } from '../types'

defineProps<{ fullWidth?: boolean }>()
const semesterId = defineModel<string>('semesterId', { default: '' })

const { can } = useRoleGuard()
const semesters = ref<Semester[]>([])

onMounted(async () => {
  if (!can('semesters.read')) return
  semesters.value = await fetchAllPages((page, limit) =>
    semesterApi.getSemesters({ page, limit }),
  ).catch(() => [])
})
</script>

<template>
  <AcademicPeriodSelects
    v-model:semester-id="semesterId"
    :semesters="semesters"
    :full-width="fullWidth"
  />
</template>
