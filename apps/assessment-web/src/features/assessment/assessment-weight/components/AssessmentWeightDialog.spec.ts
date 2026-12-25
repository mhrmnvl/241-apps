// @vitest-environment happy-dom
import { beforeEach, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import AssessmentWeightDialog from './AssessmentWeightDialog.vue'

const { getWeights, replaceWeights } = vi.hoisted(() => ({
  getWeights: vi.fn(),
  replaceWeights: vi.fn(),
}))
vi.mock('../api/assessmentWeightApi', () => ({
  assessmentWeightApi: { getWeights, replaceWeights },
}))

const openDialog = async () => {
  const wrapper = mount(AssessmentWeightDialog, {
    props: { open: true, teachingAssignmentId: 'ta-1' },
  })
  await flushPromises()
  return wrapper
}

beforeEach(() => vi.clearAllMocks())

it('stays open once the saved weights are read', async () => {
  getWeights.mockResolvedValue([])

  expect((await openDialog()).emitted('update:open')).toBeUndefined()
})

it('closes when the saved weights cannot be read, so they are never overwritten blindly', async () => {
  getWeights.mockRejectedValue(new Error('down'))

  expect((await openDialog()).emitted('update:open')).toEqual([[false]])
})
