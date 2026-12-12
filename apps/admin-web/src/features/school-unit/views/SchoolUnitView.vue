<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { PencilLine } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import SchoolUnitDetailCard from '../components/SchoolUnitDetailCard.vue'
import { useSchoolUnit } from '../composables/useSchoolUnit'

const router = useRouter()
const { can } = useRoleGuard()
const { schoolUnit, address, isLoading, loadError, isNotSetUp } =
  useSchoolUnit()

const canEdit = computed(() =>
  can('school-units.update', 'school-units.create'),
)

const isEditDisabled = computed(
  () => isLoading.value || (Boolean(loadError.value) && !isNotSetUp.value),
)
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Profil Sekolah</CardTitle>
        <Button
          v-if="canEdit"
          type="button"
          data-testid="edit-school-unit-button"
          :disabled="isEditDisabled"
          @click="() => void router.push('/school-unit/edit')"
        >
          <PencilLine class="size-4" />
          Ubah Data
        </Button>
      </CardHeader>

      <SchoolUnitDetailCard
        :school-unit="schoolUnit"
        :address="address"
        :is-loading="isLoading"
        :load-error="loadError"
      />
    </Card>
  </div>
</template>
