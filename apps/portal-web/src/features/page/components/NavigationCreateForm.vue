<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { navItemFormSchema } from '../schemas/pageSchemas'
import {
  NAV_ROUTE_KEYS,
  type CreateNavItemInput,
  type PortalPage,
} from '../types'

defineProps<{
  publishedPages: PortalPage[]
  submitting: boolean
}>()

const emit = defineEmits<{
  create: [payload: CreateNavItemInput]
}>()

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: navItemFormSchema,
  initialValues: {
    label: '',
    destination: 'route' as const,
    routeKey: 'berita',
    pageId: '',
    externalUrl: '',
  },
})

const onSubmit = handleSubmit((form) => {
  const base = { label: form.label.trim() }
  if (form.destination === 'page') {
    emit('create', { ...base, pageId: form.pageId })
  } else if (form.destination === 'route') {
    emit('create', { ...base, routeKey: form.routeKey })
  } else {
    emit('create', { ...base, externalUrl: form.externalUrl.trim() })
  }
  resetForm({
    values: {
      label: '',
      destination: form.destination,
      routeKey: 'berita',
      pageId: '',
      externalUrl: '',
    },
  })
})
</script>

<template>
  <form
    class="grid gap-3 rounded-md border p-4 sm:grid-cols-4"
    @submit.prevent="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="label"
      label="Label Menu"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          placeholder="mis. Profil Madrasah"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="destination"
      label="Jenis Tujuan"
    >
      <FormControl>
        <Select
          :model-value="String(componentField.modelValue ?? 'route')"
          @update:model-value="setFieldValue('destination', String($event))"
        >
          <SelectTrigger>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="route">Daftar Konten</SelectItem>
            <SelectItem value="page">Halaman Statis</SelectItem>
            <SelectItem value="external">Tautan Eksternal</SelectItem>
          </SelectContent>
        </Select>
      </FormControl>
    </FloatingField>

    <FloatingField
      v-if="values.destination === 'route'"
      v-slot="{ componentField }"
      name="routeKey"
      label="Daftar Tujuan"
    >
      <FormControl>
        <Select
          :model-value="String(componentField.modelValue ?? 'berita')"
          @update:model-value="setFieldValue('routeKey', String($event))"
        >
          <SelectTrigger>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="item in NAV_ROUTE_KEYS"
              :key="item.value"
              :value="item.value"
            >
              {{ item.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FormControl>
    </FloatingField>

    <FloatingField
      v-else-if="values.destination === 'page'"
      v-slot="{ componentField }"
      name="pageId"
      label="Halaman Tujuan"
      required
    >
      <FormControl>
        <Select
          :model-value="String(componentField.modelValue ?? '')"
          @update:model-value="setFieldValue('pageId', String($event))"
        >
          <SelectTrigger>
            <SelectValue placeholder="Pilih halaman terbit" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="page in publishedPages"
              :key="page.id"
              :value="page.id"
            >
              {{ page.title }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FormControl>
    </FloatingField>

    <FloatingField
      v-else
      v-slot="{ componentField }"
      name="externalUrl"
      label="Alamat Tautan"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          placeholder="https://..."
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <div class="flex items-end">
      <Button
        type="submit"
        class="w-full"
        :disabled="submitting"
      >
        <Plus class="size-4" />
        Tambah Menu
      </Button>
    </div>
  </form>
</template>
