<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { PencilLine } from '@lucide/vue'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import SchoolLocationDialog from '../components/SchoolLocationDialog.vue'
import SchoolUnitAddressCard from '../components/SchoolUnitAddressCard.vue'
import SchoolUnitIdentityCard from '../components/SchoolUnitIdentityCard.vue'
import SchoolUnitSocialMediaCard from '../components/SchoolUnitSocialMediaCard.vue'
import { useSchoolUnit } from '../composables/useSchoolUnit'

const router = useRouter()
const { can } = useRoleGuard()
const {
  schoolUnit,
  address,
  isLoading,
  isFetching,
  loadError,
  isNotSetUp,
  reload,
} = useSchoolUnit()

const isLocationDialogOpen = ref(false)

const canEdit = computed(() =>
  can('school-units.update', 'school-units.create'),
)
</script>

<template>
  <PageCard title="Profil Sekolah">
    <template
      v-if="canEdit"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        data-testid="edit-school-unit-button"
        :disabled="isLoading || Boolean(loadError)"
        @click="() => void router.push('/school-unit/edit')"
      >
        <PencilLine class="size-4" />
        Ubah Data
      </Button>
    </template>

    <template v-if="isLoading">
      <Skeleton class="h-64 w-full rounded-lg" />
      <div class="grid gap-4 lg:grid-cols-2">
        <Skeleton
          v-for="n in 2"
          :key="n"
          class="h-64 w-full rounded-lg"
        />
      </div>
    </template>

    <ServiceUnavailable
      v-else-if="loadError"
      subject="Profil sekolah"
      :message="loadError"
      :retry="reload"
      :is-retrying="isFetching"
    />

    <p
      v-else-if="isNotSetUp"
      class="py-8 text-center text-muted-foreground"
    >
      Profil sekolah belum diisi.
    </p>

    <template v-else>
      <SchoolUnitIdentityCard :school-unit="schoolUnit" />
      <SchoolUnitAddressCard
        :address="address"
        :map-title="schoolUnit.surname || schoolUnit.name"
        @open-map="isLocationDialogOpen = true"
      />
      <SchoolUnitSocialMediaCard :social-medias="schoolUnit.socialMedias" />
    </template>

    <template #dialogs>
      <SchoolLocationDialog
        v-model:open="isLocationDialogOpen"
        :address="address"
      />
    </template>
  </PageCard>
</template>
