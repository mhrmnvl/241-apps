// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, ref } from 'vue'
import { examEventService } from '../services/examEventService'
import { useEventWorkspace } from './useEventWorkspace'

vi.mock('vue-router', () => ({
  useRoute: () => ({ params: {}, query: {} }),
  useRouter: () => ({ replace: vi.fn() }),
}))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({ user: ref({ id: 'u1' }) }),
  useRoleGuard: () => ({ can: () => true }),
}))

const failed = { success: false as const, error: 'gangguan' }

async function openWorkspace() {
  let workspace!: ReturnType<typeof useEventWorkspace>
  mount(
    defineComponent({
      setup() {
        workspace = useEventWorkspace()
        return () => null
      },
    }),
  )
  await flushPromises()
  return workspace
}

describe('useEventWorkspace', () => {
  beforeEach(() => {
    localStorage.clear()
    vi.spyOn(examEventService, 'loadAllEvents').mockResolvedValue({
      success: true,
      data: [{ id: 'e1', status: 'ACTIVE' }] as never,
    })
    vi.spyOn(examEventService, 'loadEvent').mockResolvedValue({
      success: true,
      data: { id: 'e1', status: 'ACTIVE' } as never,
    })
    vi.spyOn(examEventService, 'loadRooms').mockResolvedValue({
      success: true,
      data: [],
    })
  })

  it('opens the active exam period', async () => {
    const workspace = await openWorkspace()

    expect(workspace.event.value?.id).toBe('e1')
    expect(workspace.loadFailed.value).toBe(false)
  })

  it('reports a failure when the exam periods cannot be loaded', async () => {
    vi.mocked(examEventService.loadAllEvents).mockResolvedValue(failed)

    const workspace = await openWorkspace()

    expect(workspace.loadFailed.value).toBe(true)
  })

  it('reports a failure when the rooms cannot be loaded', async () => {
    vi.mocked(examEventService.loadRooms).mockResolvedValue(failed)

    const workspace = await openWorkspace()

    expect(workspace.loadFailed.value).toBe(true)
  })
})
