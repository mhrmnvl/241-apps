// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { defineComponent, nextTick, reactive, type PropType } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import ReferenceListView from './ReferenceListView.vue'

const route = reactive<{ meta: { referenceList?: string } }>({
  meta: { referenceList: 'transportations' },
})
const mountedLabels: string[] = []

vi.mock('vue-router', () => ({ useRoute: () => route }))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))
vi.mock('@/features/academic/reference-data', () => ({
  ReferenceCrudView: defineComponent({
    props: {
      config: {
        type: Object as PropType<{ entityLabel: { singular: string } }>,
        required: true,
      },
    },
    mounted() {
      mountedLabels.push(this.config.entityLabel.singular)
    },
    template: '<div />',
  }),
}))

describe('ReferenceListView', () => {
  beforeEach(() => {
    mountedLabels.length = 0
    route.meta.referenceList = 'transportations'
  })

  it('remounts ReferenceCrudView with the new list when navigating between two reference lists', async () => {
    mount(ReferenceListView)
    route.meta.referenceList = 'domiciles'
    await nextTick()

    expect(mountedLabels).toEqual(['Transportasi', 'Domisili'])
  })
})
