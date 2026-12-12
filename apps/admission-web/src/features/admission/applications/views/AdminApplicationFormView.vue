<script setup lang="ts">
import { useQueryClient } from '@tanstack/vue-query'
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import ApplicationFormView from '../../applicant/views/ApplicationFormView.vue'
import { admissionKeys } from '../../shared/queryKeys'
import { createAdminApplicationFormSource } from '../composables/useAdminRegistration'

const route = useRoute()
const queryClient = useQueryClient()
const applicationId = computed(() => String(route.params.id ?? ''))

const adminSource = computed(() =>
  createAdminApplicationFormSource(applicationId.value, async () => {
    await queryClient.invalidateQueries({
      queryKey: admissionKeys.applications.all,
    })
  }),
)
</script>

<template>
  <ApplicationFormView
    :key="applicationId"
    :admin-source="adminSource"
    :admin-application-id="applicationId"
  />
</template>
