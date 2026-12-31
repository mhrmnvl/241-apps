<script setup lang="ts">
import { computed, type Component } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import type {
  SchoolLiveSnapshot,
  SchoolProfileFormValues,
  SchoolProfileTab,
} from '../types'
import { pageOfPart, PROFILE_PAGES } from '../utils/profileParts'
import ProfileAboutTab from './ProfileAboutTab.vue'
import ProfileAccreditationTab from './ProfileAccreditationTab.vue'
import ProfileDayActivitiesTab from './ProfileDayActivitiesTab.vue'
import ProfileDownloadsTab from './ProfileDownloadsTab.vue'
import ProfileHeroTab from './ProfileHeroTab.vue'
import ProfileLettersTab from './ProfileLettersTab.vue'
import ProfileLiveSnapshotTab from './ProfileLiveSnapshotTab.vue'
import ProfileMilestonesTab from './ProfileMilestonesTab.vue'
import ProfileGraduatesTab from './ProfileGraduatesTab.vue'
import ProfileOrganizationsTab from './ProfileOrganizationsTab.vue'
import ProfileStructureTab from './ProfileStructureTab.vue'
import ProfileFacilitiesTab from './ProfileFacilitiesTab.vue'
import ProfilePillarsTab from './ProfilePillarsTab.vue'
import ProfileSafetyGuidesTab from './ProfileSafetyGuidesTab.vue'
import ProfileSupportWaysTab from './ProfileSupportWaysTab.vue'
import ProfileUniformsTab from './ProfileUniformsTab.vue'
import ProfileVideoTab from './ProfileVideoTab.vue'
import ProfileVisitTab from './ProfileVisitTab.vue'
import ProfileVisionTab from './ProfileVisionTab.vue'

defineProps<{
  values: SchoolProfileFormValues
  snapshot: SchoolLiveSnapshot
  disabled: boolean
  uploadedUrls: Record<string, string>
  helpers: ProfileArrayHelpers
}>()

const emit = defineEmits<{
  uploaded: [payload: { id: string; url: string }]
}>()

const activeTab = defineModel<SchoolProfileTab>({ required: true })

const PART_TABS: Partial<Record<SchoolProfileTab, Component>> = {
  vision: ProfileVisionTab,
  accreditation: ProfileAccreditationTab,
  structure: ProfileStructureTab,
  milestones: ProfileMilestonesTab,
  graduates: ProfileGraduatesTab,
  dayActivities: ProfileDayActivitiesTab,
  organizations: ProfileOrganizationsTab,
  letters: ProfileLettersTab,
  downloads: ProfileDownloadsTab,
  facilities: ProfileFacilitiesTab,
  uniforms: ProfileUniformsTab,
  video: ProfileVideoTab,
  visit: ProfileVisitTab,
  pillars: ProfilePillarsTab,
  supportWays: ProfileSupportWaysTab,
  safetyGuides: ProfileSafetyGuidesTab,
}

const activePage = computed({
  get: () => pageOfPart(activeTab.value),
  set: (id) => {
    const page = PROFILE_PAGES.find((item) => item.id === id)
    activeTab.value = page?.parts[0]?.id ?? 'live'
  },
})
</script>

<template>
  <Tabs v-model="activePage">
    <TabsList aria-label="Halaman situs">
      <TabsTrigger
        v-for="page in PROFILE_PAGES"
        :key="page.id"
        :value="page.id"
      >
        {{ page.label }}
      </TabsTrigger>
      <TabsTrigger value="live">Data Live</TabsTrigger>
    </TabsList>
    <TabsContent
      v-for="page in PROFILE_PAGES"
      v-show="activePage === page.id"
      :key="page.id"
      force-mount
      :value="page.id"
    >
      <Tabs v-model="activeTab">
        <TabsList :aria-label="`Bagian ${page.label}`">
          <TabsTrigger
            v-for="part in page.parts"
            :key="part.id"
            :value="part.id"
          >
            {{ part.label }}
            <Badge :variant="part.isFilled(values) ? 'success' : 'secondary'">
              {{ part.isFilled(values) ? 'Terisi' : 'Kosong' }}
            </Badge>
          </TabsTrigger>
        </TabsList>
        <TabsContent
          v-for="part in page.parts"
          v-show="activeTab === part.id"
          :key="part.id"
          force-mount
          :value="part.id"
        >
          <ProfileHeroTab
            v-if="part.id === 'hero'"
            :slides="values.hero.slides"
            :disabled="disabled"
            :uploaded-urls="uploadedUrls"
            :helpers="helpers"
            @uploaded="emit('uploaded', $event)"
          />
          <ProfileAboutTab
            v-else-if="part.id === 'about'"
            :principal-photo-file-id="values.about.principalPhotoFileId"
            :disabled="disabled"
            :uploaded-urls="uploadedUrls"
            :helpers="helpers"
            @uploaded="emit('uploaded', $event)"
          />
          <component
            :is="PART_TABS[part.id]"
            v-else
            :values="values"
            :disabled="disabled"
            :helpers="helpers"
          />
        </TabsContent>
      </Tabs>
    </TabsContent>
    <TabsContent
      v-show="activePage === 'live'"
      force-mount
      value="live"
    >
      <ProfileLiveSnapshotTab :snapshot="snapshot" />
    </TabsContent>
  </Tabs>
</template>
