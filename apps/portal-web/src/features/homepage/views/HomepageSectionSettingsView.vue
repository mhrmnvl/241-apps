<script setup lang="ts">
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="w-full overflow-hidden"
    >
      <CardHeader standard>
        <div>
          <CardTitle size="lg">Beranda</CardTitle>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-4"
      >
        <p
          v-if="sectionsQuery.isPending.value"
          class="text-sm text-muted-foreground"
        >
          Memuat…
        </p>

        <HomepageSectionRow
          v-for="section in sections"
          v-else
          :key="section.key"
          :section="section"
          :disabled="isDisabled"
          @save="handleSave"
        />
      </CardContent>
    </Card>
  </div>
</template>
