<script setup lang="ts">
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import type { PreviewableFile } from '../../shared/types'
import type { ApplicationReviewDto } from '../types'
import ApplicationAchievementsCard from './ApplicationAchievementsCard.vue'
import ApplicationAddressSchoolCard from './ApplicationAddressSchoolCard.vue'
import ApplicationDocumentsCard from './ApplicationDocumentsCard.vue'
import ApplicationParentsCard from './ApplicationParentsCard.vue'
import ApplicationPaymentCard from './ApplicationPaymentCard.vue'
import ApplicationPersonalCard from './ApplicationPersonalCard.vue'

defineProps<{
  application: ApplicationReviewDto
  canReviewDocs: boolean
  canVerifyPayment: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  preview: [file: PreviewableFile]
  approveDoc: [docId: string]
  rejectDoc: [docId: string]
  approvePayment: []
  rejectPayment: []
}>()

const activeTab = defineModel<string>({ required: true })
</script>

<template>
  <Tabs
    v-model="activeTab"
    class="shrink-0"
  >
    <TabsList class="flex-wrap">
      <TabsTrigger value="personal">Data Diri</TabsTrigger>
      <TabsTrigger value="parents">Orang Tua</TabsTrigger>
      <TabsTrigger value="address">Alamat &amp; Sekolah</TabsTrigger>
      <TabsTrigger value="achievements">Prestasi</TabsTrigger>
      <TabsTrigger value="documents">Berkas</TabsTrigger>
      <TabsTrigger value="payment">Pembayaran</TabsTrigger>
    </TabsList>

    <TabsContent value="personal">
      <ApplicationPersonalCard :application="application" />
    </TabsContent>
    <TabsContent value="parents">
      <ApplicationParentsCard :parents="application.parents" />
    </TabsContent>
    <TabsContent value="address">
      <ApplicationAddressSchoolCard :application="application" />
    </TabsContent>
    <TabsContent value="achievements">
      <ApplicationAchievementsCard
        :achievements="application.achievements"
        :scholarships="application.scholarships"
        @preview="emit('preview', $event)"
      />
    </TabsContent>
    <TabsContent value="documents">
      <ApplicationDocumentsCard
        :application="application"
        :can-review-docs="canReviewDocs"
        :acting="acting"
        @preview="emit('preview', $event)"
        @approve-doc="emit('approveDoc', $event)"
        @reject-doc="emit('rejectDoc', $event)"
      />
    </TabsContent>
    <TabsContent value="payment">
      <ApplicationPaymentCard
        :payment="application.payment"
        :can-verify-payment="canVerifyPayment"
        :acting="acting"
        @preview="emit('preview', $event)"
        @approve="emit('approvePayment')"
        @reject="emit('rejectPayment')"
      />
    </TabsContent>
  </Tabs>
</template>
