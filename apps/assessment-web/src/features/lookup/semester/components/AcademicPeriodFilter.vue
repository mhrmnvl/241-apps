<script setup lang="ts">
import { computed } from 'vue'
import { AcademicPeriodSelects } from '@mts241alikhlash/platform/period'
import { useSemestersQuery } from '../composables/useSemestersQuery'
import type { Semester } from '../types'

const props = defineProps<{ semesters?: Semester[]; fullWidth?: boolean }>()
const semesterId = defineModel<string>('semesterId', { default: '' })

const semestersQuery = useSemestersQuery({
  enabled: computed(() => props.semesters === undefined),
})
const available = computed(
  () => props.semesters ?? semestersQuery.data.value ?? [],
)
</script>

<template>
  <AcademicPeriodSelects
    v-model:semester-id="semesterId"
    :semesters="available"
    :full-width="fullWidth"
    :failed="semestersQuery.isLoadingError.value"
    @retry="semestersQuery.refetch()"
  />
</template>
