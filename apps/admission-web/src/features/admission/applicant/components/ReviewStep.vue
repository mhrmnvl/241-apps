<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { computed } from 'vue'
import type { CompletenessItem } from '../domain/applicationCompleteness'
import type {
  AddressForm,
  FormApplicationRecord,
  ParentForm,
  PersonalForm,
  SchoolForm,
} from '../types'
import ReviewAddressSchoolDocs from './ReviewAddressSchoolDocs.vue'
import ReviewPersonalParents from './ReviewPersonalParents.vue'

const props = defineProps<{
  personal: PersonalForm
  parents: ParentForm[]
  address: AddressForm
  school: SchoolForm
  application: FormApplicationRecord
  editable: boolean
  completeness: CompletenessItem[]
  onGoToStep: (step: number) => void
}>()

const missing = computed(() => props.completeness.filter((item) => !item.done))
</script>

<template>
  <div class="space-y-4 text-control">
    <Card
      v-if="editable && missing.length"
      gap="none"
    >
      <CardHeader standard>
        <CardTitle size="md">Kelengkapan Data</CardTitle>
      </CardHeader>
      <CardContent variant="flush">
        <ul class="divide-y">
          <li
            v-for="item in missing"
            :key="item.step"
            class="flex items-center gap-3 px-4 py-2"
          >
            <div class="min-w-0 flex-1">
              <p class="font-medium">{{ item.label }}</p>
              <p
                v-if="item.detail"
                class="text-destructive"
              >
                {{ item.detail }}
              </p>
            </div>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="onGoToStep(item.step)"
            >
              Lengkapi
            </Button>
          </li>
        </ul>
      </CardContent>
    </Card>

    <ReviewPersonalParents
      :personal="personal"
      :parents="parents"
    />

    <ReviewAddressSchoolDocs
      :address="address"
      :school="school"
      :application="application"
    />
  </div>
</template>
