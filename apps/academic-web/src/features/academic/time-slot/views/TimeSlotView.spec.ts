// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import { timeSlotApi } from '../api/timeSlotApi'
import type { TimeSlot } from '../types'
import TimeSlotView from './TimeSlotView.vue'

it('keeps the leave warning after a refused save and clears it after a successful save', async () => {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'officer',
    username: 'officer',
    isActive: true,
    name: 'Staf',
    roles: [],
    permissions: ['time-slots.read', 'time-slots.update'],
  })
  const slot: TimeSlot = {
    id: 'first',
    name: 'Jam 1',
    startTime: '07:00',
    endTime: '07:40',
    order: 1,
    typeId: 'lesson',
    type: {
      id: 'lesson',
      name: 'Pelajaran',
      code: 'LESSON',
      isLesson: true,
      days: [],
      defaultDurationMinutes: 40,
    },
  }
  vi.spyOn(timeSlotApi, 'list').mockResolvedValue([slot])
  vi.spyOn(timeSlotApi, 'listTypes').mockResolvedValue([slot.type])
  const save = vi
    .spyOn(timeSlotApi, 'save')
    .mockRejectedValueOnce(new Error('offline'))
    .mockResolvedValueOnce([{ ...slot, name: 'Jam pertama' }])
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: TimeSlotView }],
  })
  await router.push('/')
  const wrapper = mount(RouterView, { global: { plugins: [pinia, router] } })
  try {
    await flushPromises()
    const changes = wrapper.getComponent(UnsavedChangesDialog)
    expect(changes.props('hasChanges')).toBe(false)
    await wrapper
      .get('input[placeholder="cth: Jam ke-1"]')
      .setValue('Jam pertama')
    const button = wrapper
      .findAll('button')
      .find((item) => item.text() === 'Simpan')!
    expect(changes.props('hasChanges')).toBe(true)
    await button.trigger('click')
    await flushPromises()
    expect(changes.props('hasChanges')).toBe(true)
    await button.trigger('click')
    await flushPromises()
    expect(save).toHaveBeenLastCalledWith([
      expect.objectContaining({ id: 'first', name: 'Jam pertama' }),
    ])
    expect(changes.props('hasChanges')).toBe(false)
  } finally {
    wrapper.unmount()
    vi.restoreAllMocks()
  }
})
