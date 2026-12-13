<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import AcademicSettingCard from '../components/AcademicSettingCard.vue'
import SchoolIdentitySection from '../components/SchoolIdentitySection.vue'
import { useAcademicSetting } from '../composables/useAcademicSetting'

const setting = useAcademicSetting()
const { can } = useRoleGuard()
</script>

<template>
  <AcademicSettingCard
    title="Identitas Madrasah"
    :setting="setting"
    loading-text="Memuat identitas madrasah..."
  >
    <SchoolIdentitySection
      v-model:name="setting.draftSchoolName.value"
      v-model:address="setting.draftSchoolAddress.value"
      :is-saving="setting.isSaving.value"
      :can-edit="can('academic-settings.update')"
    />
  </AcademicSettingCard>
</template>
