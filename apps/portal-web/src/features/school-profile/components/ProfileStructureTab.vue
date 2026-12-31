<script setup lang="ts">
import { computed } from 'vue'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import type { SchoolProfileFormValues } from '../types'
import ProfileExampleButton from './ProfileExampleButton.vue'
import ProfileNeedsList from './ProfileNeedsList.vue'
import ProfileRolesList from './ProfileRolesList.vue'

const props = defineProps<{
  values: SchoolProfileFormValues
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()

const replaces = computed(() => {
  const { roles, needs } = props.values.structure
  return roles.length + needs.length > 0
    ? `${roles.length} jabatan dan ${needs.length} urusan`
    : null
})
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <p class="text-control text-muted-foreground">
        Bagan jabatan di madrasah, dan siapa yang menangani tiap urusan.
      </p>
      <ProfileExampleButton
        :replaces="replaces"
        :disabled="disabled"
        @fill="helpers.fillStructure"
      />
    </div>
    <ProfileRolesList
      :roles="values.structure.roles"
      :needs="values.structure.needs"
      :disabled="disabled"
      :helpers="helpers"
    />
    <ProfileNeedsList
      :roles="values.structure.roles"
      :needs="values.structure.needs"
      :disabled="disabled"
      :helpers="helpers"
    />
  </div>
</template>
