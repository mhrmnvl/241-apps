<script setup lang="ts">
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { compressImage } from '@mts241alikhlash/web-shared/utils/compress-image'
import { useRouter, useRoute } from 'vue-router'
import { BackButton } from '@mts241alikhlash/ui'
import { onMounted, ref } from 'vue'
import { Card } from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import { Camera, Loader2, PencilLine, Trash2 } from '@lucide/vue'
import { Avatar, AvatarImage, AvatarFallback } from '@mts241alikhlash/ui/avatar'

import PersonalInfoTab from '../components/PersonalInfoTab.vue'
import SchoolIdentityCard from '../components/SchoolIdentityCard.vue'
import { EditAddressDialog } from '../../address'
import AddressInfoTab from '../components/AddressInfoTab.vue'
import ChangePasswordSection from '../components/ChangePasswordSection.vue'

import { PROFILE_TABS, useProfileView } from '../composables/useProfileView'

const route = useRoute()

const router = useRouter()

const {
  activeTab,
  tab,
  editAction,
  startEdit,
  showEditAddress,
  loading,
  profile,
  initials,
  profileSubtitle,
  userId,
  isOwnProfile,
  isUploadingPhoto,
  reloadProfile,
  setPhoto,
  clearPhoto,
} = useProfileView()

const photoInput = ref<HTMLInputElement | null>(null)

async function onPhotoPicked(event: Event) {
  const input = event.target as HTMLInputElement
  const picked = input.files?.[0]
  input.value = ''
  const file = picked && (await compressImage(picked))
  if (file) await setPhoto(file)
}

onMounted(reloadProfile)

useBreadcrumbs(() => {
  const name = isOwnProfile.value ? null : profile.value?.name
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})
</script>

<template>
  <div class="p-4 md:p-6 lg:p-8">
    <div
      v-if="loading"
      class="flex items-center justify-center min-h-[500px] bg-card shadow-sm shadow-black/5 ring-1 ring-black/4"
    >
      <div class="flex flex-col items-center gap-3">
        <Loader2 class="size-8 animate-spin text-muted-foreground" />
        <p class="text-sm text-muted-foreground">Memuat data profil...</p>
      </div>
    </div>

    <Card
      v-else-if="profile"
      class="overflow-hidden shadow-sm shadow-black/5 ring-1 ring-black/4 bg-card border-none"
    >
      <Tabs
        v-model="activeTab"
        class="w-full"
      >
        <div class="grid grid-cols-1 lg:grid-cols-4">
          <div
            class="lg:col-span-1 p-6 lg:border-r border-border/60 flex flex-col gap-6"
          >
            <BackButton
              v-if="!isOwnProfile"
              label="Kembali ke halaman sebelumnya"
              class="self-start"
              @click="router.back()"
            />
            <div class="flex flex-col items-center text-center shrink-0">
              <div class="relative shrink-0 mb-4">
                <Avatar class="size-24 border-2 border-primary/20">
                  <AvatarImage
                    v-if="profile.avatarUrl"
                    :src="profile.avatarUrl"
                    :alt="profile.name"
                  />
                  <AvatarFallback
                    class="bg-primary/10 text-2xl font-semibold text-primary"
                  >
                    {{ initials }}
                  </AvatarFallback>
                </Avatar>

                <template v-if="isOwnProfile">
                  <input
                    ref="photoInput"
                    type="file"
                    accept="image/jpeg,image/png,image/webp,image/avif"
                    class="hidden"
                    @change="onPhotoPicked"
                  />
                  <TooltipProvider :delay-duration="300">
                    <Tooltip>
                      <TooltipTrigger as-child>
                        <button
                          type="button"
                          :aria-label="
                            profile.avatarUrl ? 'Ganti foto' : 'Unggah foto'
                          "
                          :disabled="isUploadingPhoto"
                          class="absolute -bottom-1 -right-1 flex size-8 items-center justify-center rounded-full border-2 border-background bg-primary text-primary-foreground shadow-sm transition-opacity hover:opacity-90 disabled:opacity-50 cursor-pointer"
                          @click="photoInput?.click()"
                        >
                          <Loader2
                            v-if="isUploadingPhoto"
                            class="size-4 animate-spin"
                          />
                          <Camera
                            v-else
                            class="size-4"
                          />
                        </button>
                      </TooltipTrigger>
                      <TooltipContent side="bottom">
                        {{ profile.avatarUrl ? 'Ganti foto' : 'Unggah foto' }}
                      </TooltipContent>
                    </Tooltip>
                    <Tooltip v-if="profile.avatarUrl && !isUploadingPhoto">
                      <TooltipTrigger as-child>
                        <button
                          type="button"
                          aria-label="Hapus foto"
                          class="absolute -bottom-1 -left-1 flex size-8 items-center justify-center rounded-full border-2 border-background bg-destructive text-destructive-foreground shadow-sm transition-opacity hover:opacity-90 cursor-pointer"
                          @click="clearPhoto"
                        >
                          <Trash2 class="size-4" />
                        </button>
                      </TooltipTrigger>
                      <TooltipContent side="bottom">
                        Hapus foto
                      </TooltipContent>
                    </Tooltip>
                  </TooltipProvider>
                </template>
              </div>

              <h2 class="text-xl font-semibold text-foreground line-clamp-2">
                {{ profile.name }}
              </h2>
              <p class="text-xs font-medium text-muted-foreground mt-1">
                {{ profileSubtitle }}
              </p>
            </div>

            <div class="lg:hidden w-full shrink-0">
              <Select v-model="activeTab">
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih Tab" />
                </SelectTrigger>
                <SelectContent>
                  <SelectGroup>
                    <SelectItem
                      v-for="({ label }, key) in PROFILE_TABS"
                      :key="key"
                      :value="key"
                    >
                      {{ label }}
                    </SelectItem>
                  </SelectGroup>
                </SelectContent>
              </Select>
            </div>

            <TabsList
              class="hidden lg:flex flex-col gap-1 w-full bg-transparent border-0 h-auto p-0 select-none items-stretch justify-start"
            >
              <TabsTrigger
                v-for="({ label }, key) in PROFILE_TABS"
                :key="key"
                :value="key"
                class="justify-start px-3 py-2 h-[var(--control-h-md,2rem)] text-left w-full border-0 rounded-md bg-transparent text-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground data-[state=active]:bg-sidebar-accent data-[state=active]:font-medium data-[state=active]:text-sidebar-accent-foreground shadow-none data-[state=active]:shadow-none transition-all duration-200 cursor-pointer"
              >
                {{ label }}
              </TabsTrigger>
            </TabsList>
          </div>

          <div class="lg:col-span-3 flex flex-col">
            <div
              class="px-6 py-3.5 border-b border-border/60 shrink-0 flex items-center justify-between"
            >
              <h3 class="text-lg font-semibold tracking-tight text-foreground">
                {{ tab.label }}
              </h3>
              <Button
                v-if="editAction"
                size="sm"
                class="gap-1.5 cursor-pointer"
                @click="startEdit"
              >
                <PencilLine class="size-3.5" />
                {{ editAction }}
              </Button>
            </div>

            <div class="p-6 lg:p-6 lg:pt-1">
              <TabsContent
                value="personal"
                class="mt-0 focus-visible:outline-none focus-visible:ring-0 animate-in fade-in-50 duration-200"
              >
                <PersonalInfoTab :profile="profile" />

                <SchoolIdentityCard
                  v-if="profile.schoolIdentity"
                  :data="profile.schoolIdentity"
                  class="mt-6"
                />
              </TabsContent>

              <TabsContent
                value="address"
                class="mt-0 focus-visible:outline-none focus-visible:ring-0 animate-in fade-in-50 duration-200"
              >
                <AddressInfoTab :address="profile.address" />
              </TabsContent>

              <TabsContent
                value="security"
                class="mt-0 focus-visible:outline-none focus-visible:ring-0 animate-in fade-in-50 duration-200"
              >
                <ChangePasswordSection />
              </TabsContent>
            </div>
          </div>
        </div>
      </Tabs>
    </Card>
  </div>

  <EditAddressDialog
    v-model:open="showEditAddress"
    :address="profile?.address ?? null"
    :user-id="userId"
    @saved="reloadProfile"
  />
</template>
