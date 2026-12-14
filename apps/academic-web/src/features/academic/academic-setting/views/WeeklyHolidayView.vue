<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import AcademicSettingCard from '../components/AcademicSettingCard.vue'
import WeeklyHolidaysSection from '../components/WeeklyHolidaysSection.vue'
import { useAcademicSetting } from '../composables/useAcademicSetting'

const setting = useAcademicSetting()
const { can } = useRoleGuard()
</script>

<template>
  <AcademicSettingCard
    title="Hari Libur Mingguan"
    :setting="setting"
    loading-text="Memuat hari libur mingguan..."
    hide-controls
  >
    <WeeklyHolidaysSection
      :draft="setting.draftHolidays.value"
      :is-saving="setting.isSaving.value"
      :can-edit="can('academic-settings.update')"
      @toggle="setting.toggleHoliday"
      @save="void setting.save()"
      @reset="setting.reset"
    />
  </AcademicSettingCard>
</template>
