import { computed, shallowRef, watch, type ShallowRef } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoute, useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useForm, type FormSchema } from '@mts241alikhlash/ui/form'
import { isConflictError } from '@/shared/api/errorParser'
import type {
  PublishableItem,
  PublishingFeature,
  PublishingFormState,
} from '../types'
import { usePublishingMutations } from './usePublishingMutations'

interface PublishingFormOptions<
  Item extends PublishableItem,
  Body extends object,
  Values extends Record<string, unknown>,
  Checked,
> {
  feature: PublishingFeature<Item, Body>
  schema: FormSchema<Values, Checked>
  emptyValues: Values
  toValues: (item: Item) => Values
  toBody: (values: Checked) => Body
}

export function usePublishingForm<
  Item extends PublishableItem,
  Body extends object,
  Values extends Record<string, unknown>,
  Checked,
>(options: PublishingFormOptions<Item, Body, Values, Checked>) {
  const { feature } = options
  const route = useRoute()
  const router = useRouter()
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const mutations = usePublishingMutations(feature)

  const editId = computed(() =>
    typeof route.params.id === 'string' ? route.params.id : '',
  )
  const detailKey = (id: string) => [...feature.queryKey, 'detail', id]
  const detail = useQuery({
    queryKey: computed(() => detailKey(editId.value)),
    queryFn: () => feature.api.get(editId.value),
    enabled: computed(() => editId.value.length > 0),
  })

  const form = useForm<Values, Checked>({
    validationSchema: options.schema,
    initialValues: options.emptyValues,
  })
  const current: ShallowRef<Item | null> = shallowRef(null)
  const hasConflict = shallowRef(false)

  function accept(item: Item) {
    current.value = item
    hasConflict.value = false
    form.resetForm({ values: options.toValues(item) })
  }

  watch(
    () => detail.data.value,
    (item) => {
      if (item && !form.meta.value.dirty) accept(item)
    },
    { immediate: true },
  )

  async function attempt(step: () => Promise<Item>): Promise<Item | null> {
    try {
      const item = await step()
      queryClient.setQueryData(detailKey(item.id), item)
      accept(item)
      return item
    } catch (error: unknown) {
      hasConflict.value = isConflictError(error)
      return null
    }
  }

  function store(values: Checked): Promise<Item | null> {
    const body = options.toBody(values)
    const item = current.value
    return attempt(() =>
      item
        ? mutations.update.mutateAsync({
            id: item.id,
            body: { ...body, version: item.version },
          })
        : mutations.create.mutateAsync(body),
    )
  }

  async function save(andPublish = false) {
    await form.handleSubmit(async (values) => {
      const saved = await store(values)
      if (!saved) return
      if (andPublish) await attempt(() => mutations.publish.mutateAsync(saved))
      if (!editId.value) {
        await router.replace({
          name: feature.editRoute,
          params: { id: saved.id },
        })
      }
    })()
  }

  async function unpublish() {
    const item = current.value
    if (item) await attempt(() => mutations.unpublish.mutateAsync(item))
  }

  async function reload() {
    const { data } = await detail.refetch()
    if (data) accept(data)
  }

  const state: PublishingFormState = {
    feature,
    isUnavailable: detail.isLoadingError,
    isDirty: computed(() => form.meta.value.dirty),
    hasConflict,
    isEdit: computed(() => editId.value.length > 0),
    isBusy: computed(() => form.isSubmitting.value || detail.isFetching.value),
    status: computed(() => current.value?.status ?? 'DRAFT'),
    canPublish: computed(() => can(`${feature.permission}.publish`)),
    save,
    unpublish,
    reload,
  }
  return { form, state }
}
