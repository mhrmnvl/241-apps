<script setup lang="ts">
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Button } from '@mts241alikhlash/ui/button'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import ProfileConfirmDialog from '../components/ProfileConfirmDialog.vue'
import ProfileOutdatedAlert from '../components/ProfileOutdatedAlert.vue'
import ProfileStatusBanner from '../components/ProfileStatusBanner.vue'
import ProfileTabs from '../components/ProfileTabs.vue'
import { useSchoolProfileForm } from '../composables/useSchoolProfileForm'

const router = useRouter()
const {
  isOutdated,
  loadNewest,
  canUpdate,
  profileQuery,
  busy,
  activeTab,
  uploadedUrls,
  confirmOpen,
  confirmAction,
  form,
  saveDraft,
  askConfirm,
  runConfirm,
  fillBuiltIn,
  onUploaded,
  arrayHelpers,
} = useSchoolProfileForm()

const profileState = computed(() => profileQuery.data.value ?? null)
const loadError = computed(() =>
  profileQuery.isLoadingError.value
    ? readServiceError(
        profileQuery.error.value,
        'Gagal memuat pengaturan profil madrasah.',
      )
    : null,
)
</script>

<template>
  <PageCard title="Profil Madrasah">
    <template #actions>
      <Button
        type="button"
        variant="outline"
        :disabled="profileQuery.isPending.value || Boolean(loadError)"
        @click="router.push('/admin/profile/preview')"
      >
        Pratinjau
      </Button>
    </template>
    <p
      v-if="profileQuery.isPending.value"
      role="status"
      class="text-control text-muted-foreground"
    >
      Memuat pengaturan profil madrasah…
    </p>
    <ServiceUnavailable
      v-else-if="loadError"
      :message="loadError"
      :retry="() => void profileQuery.refetch()"
      :is-retrying="profileQuery.isFetching.value"
    />
    <template v-else-if="profileState">
      <ProfileStatusBanner
        :profile="profileState"
        :can-update="canUpdate"
        :dirty="form.meta.value.dirty"
        :busy="busy"
        @discard="askConfirm('discard')"
        @publish="askConfirm('publish')"
      />
      <ProfileOutdatedAlert
        v-if="isOutdated"
        :disabled="busy || profileQuery.isFetching.value"
        @load="loadNewest"
      />
      <ProfileTabs
        v-model="activeTab"
        :values="form.values"
        :snapshot="profileState.liveSnapshot"
        :disabled="!canUpdate || busy"
        :uploaded-urls="uploadedUrls"
        :helpers="arrayHelpers"
        @uploaded="onUploaded"
      />
    </template>
    <template
      v-if="profileState && !loadError"
      #footer
    >
      <Button
        type="button"
        variant="outline"
        :disabled="!canUpdate || busy"
        @click="fillBuiltIn"
      >
        Isi dengan bawaan
      </Button>
      <Button
        type="button"
        :disabled="!canUpdate || busy"
        @click="saveDraft"
      >
        {{ busy ? 'Menyimpan…' : 'Simpan draf' }}
      </Button>
    </template>
    <template #dialogs>
      <ProfileConfirmDialog
        :open="confirmOpen"
        :action="confirmAction"
        :busy="busy"
        @update:open="confirmOpen = $event"
        @confirm="runConfirm(confirmAction)"
      />
      <UnsavedChangesDialog :has-changes="form.meta.value.dirty" />
    </template>
  </PageCard>
</template>
