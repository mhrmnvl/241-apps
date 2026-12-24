<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import ProfileAboutTab from '../components/ProfileAboutTab.vue'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import ProfileAccreditationTab from '../components/ProfileAccreditationTab.vue'
import ProfileConfirmDialog from '../components/ProfileConfirmDialog.vue'
import ProfileHeroTab from '../components/ProfileHeroTab.vue'
import ProfileLiveSnapshotTab from '../components/ProfileLiveSnapshotTab.vue'
import ProfileStatusBanner from '../components/ProfileStatusBanner.vue'
import ProfileVisionTab from '../components/ProfileVisionTab.vue'
import { useSchoolProfileForm } from '../composables/useSchoolProfileForm'

const router = useRouter()
const {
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
  profileQuery.isError.value
    ? readServiceError(
        profileQuery.error.value,
        'Gagal memuat pengaturan profil madrasah.',
      )
    : null,
)
</script>

<template>
  <div class="space-y-4 p-4 sm:p-6">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Profil Madrasah</CardTitle>
        <Button
          type="button"
          variant="outline"
          :disabled="profileQuery.isPending.value || Boolean(loadError)"
          @click="router.push('/admin/profile/preview')"
        >
          Pratinjau
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-4"
      >
        <p
          v-if="profileQuery.isPending.value"
          role="status"
          class="text-control text-muted-foreground"
        >
          Memuat pengaturan profil madrasah…
        </p>

        <div
          v-else-if="loadError"
          role="alert"
          class="space-y-3 rounded-md border p-4"
        >
          <p class="text-control text-destructive">{{ loadError }}</p>
          <Button
            type="button"
            variant="outline"
            @click="profileQuery.refetch()"
          >
            Coba lagi
          </Button>
        </div>

        <template v-else-if="profileState">
          <ProfileStatusBanner
            :profile="profileState"
            :can-update="canUpdate"
            :dirty="form.meta.value.dirty"
            :busy="busy"
            @discard="askConfirm('discard')"
            @publish="askConfirm('publish')"
          />

          <Tabs v-model="activeTab">
            <TabsList class="flex-wrap">
              <TabsTrigger value="hero">Hero &amp; Foto</TabsTrigger>
              <TabsTrigger value="about">Sambutan &amp; Tentang</TabsTrigger>
              <TabsTrigger value="vision">Visi &amp; Misi</TabsTrigger>
              <TabsTrigger value="accreditation">
                Akreditasi &amp; Program
              </TabsTrigger>
              <TabsTrigger value="live">Data Live</TabsTrigger>
            </TabsList>

            <TabsContent
              v-show="activeTab === 'hero'"
              force-mount
              value="hero"
            >
              <ProfileHeroTab
                :slides="form.values.hero.slides"
                :disabled="!canUpdate || busy"
                :uploaded-urls="uploadedUrls"
                :helpers="arrayHelpers"
                @uploaded="onUploaded"
              />
            </TabsContent>

            <TabsContent
              v-show="activeTab === 'about'"
              force-mount
              value="about"
            >
              <ProfileAboutTab
                :principal-photo-file-id="
                  form.values.about.principalPhotoFileId
                "
                :disabled="!canUpdate || busy"
                :uploaded-urls="uploadedUrls"
                :helpers="arrayHelpers"
                @uploaded="onUploaded"
              />
            </TabsContent>

            <TabsContent
              v-show="activeTab === 'vision'"
              force-mount
              value="vision"
            >
              <ProfileVisionTab
                :missions="form.values.about.missions"
                :disabled="!canUpdate || busy"
                :helpers="arrayHelpers"
              />
            </TabsContent>

            <TabsContent
              v-show="activeTab === 'accreditation'"
              force-mount
              value="accreditation"
            >
              <ProfileAccreditationTab
                :values="form.values"
                :disabled="!canUpdate || busy"
                :helpers="arrayHelpers"
              />
            </TabsContent>

            <TabsContent
              v-show="activeTab === 'live'"
              force-mount
              value="live"
            >
              <ProfileLiveSnapshotTab :snapshot="profileState.liveSnapshot" />
            </TabsContent>
          </Tabs>
        </template>
      </CardContent>

      <CardFooter v-if="profileState && !loadError">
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
      </CardFooter>
    </Card>

    <ProfileConfirmDialog
      :open="confirmOpen"
      :action="confirmAction"
      :busy="busy"
      @update:open="confirmOpen = $event"
      @confirm="runConfirm(confirmAction)"
    />
    <UnsavedChangesDialog :is-dirty="() => form.meta.value.dirty" />
  </div>
</template>
