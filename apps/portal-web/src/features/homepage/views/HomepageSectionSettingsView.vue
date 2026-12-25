<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import HomepageSectionRow from '../components/HomepageSectionRow.vue'
import {
  useHomepageSectionsQuery,
  useUpdateHomepageSectionMutation,
} from '../composables/useHomepage'

const { can } = useRoleGuard()
const canUpdate = computed(() => can('portal-settings.update'))

const sectionsQuery = useHomepageSectionsQuery()
const updateMutation = useUpdateHomepageSectionMutation()

const sections = computed(() => sectionsQuery.data.value ?? [])
const isDisabled = computed(
  () => !canUpdate.value || updateMutation.isPending.value,
)

function handleSave(payload: {
  key: string
  itemCount: number
  isEnabled: boolean
}) {
  if (!canUpdate.value) return
  updateMutation.mutate({
    key: payload.key,
    body: {
      itemCount: payload.itemCount,
      isEnabled: payload.isEnabled,
    },
  })
}
</script>

<template>
  <PageCard title="Beranda">
    <p
      v-if="sectionsQuery.isPending.value"
      class="text-sm text-muted-foreground"
    >
      Memuat…
    </p>

    <ServiceUnavailable
      v-else-if="sectionsQuery.isLoadingError.value"
      subject="Bagian beranda"
      message="Terjadi kesalahan saat mengambil bagian halaman beranda."
      :retry="() => void sectionsQuery.refetch()"
      :is-retrying="sectionsQuery.isFetching.value"
    />

    <HomepageSectionRow
      v-for="section in sections"
      v-else
      :key="section.key"
      :section="section"
      :disabled="isDisabled"
      @save="handleSave"
    />
  </PageCard>
</template>
