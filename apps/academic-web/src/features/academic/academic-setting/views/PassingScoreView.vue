<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import AcademicSettingCard from '../components/AcademicSettingCard.vue'
import PassingScoreSection from '../components/PassingScoreSection.vue'
import { useAcademicSetting } from '../composables/useAcademicSetting'

const setting = useAcademicSetting()
const { can } = useRoleGuard()
</script>

<template>
  <AcademicSettingCard
    title="Nilai Ketuntasan Minimum (KKM)"
    :setting="setting"
    loading-text="Memuat nilai ketuntasan minimum..."
  >
    <PassingScoreSection
      :score="setting.draftPassingScore.value"
      :is-saving="setting.isSaving.value"
      :can-edit="can('academic-settings.update')"
      @update="setting.setPassingScore"
    />
  </AcademicSettingCard>
</template>
