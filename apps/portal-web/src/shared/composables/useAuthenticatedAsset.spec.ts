// @vitest-environment happy-dom
import { defineComponent, effectScope } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthenticatedAsset } from './useAuthenticatedAsset'

describe('useAuthenticatedAsset', () => {
  let nextId = 0
  let createSpy: ReturnType<typeof vi.spyOn>
  let revokeSpy: ReturnType<typeof vi.spyOn>

  beforeEach(() => {
    nextId = 0
    if (typeof URL.createObjectURL !== 'function') {
      Object.defineProperty(URL, 'createObjectURL', {
        writable: true,
        configurable: true,
        value: () => 'blob:placeholder',
      })
    }
    if (typeof URL.revokeObjectURL !== 'function') {
      Object.defineProperty(URL, 'revokeObjectURL', {
        writable: true,
        configurable: true,
        value: () => undefined,
      })
    }
    createSpy = vi
      .spyOn(URL, 'createObjectURL')
      .mockImplementation(() => `blob:portal-asset-${++nextId}`)
    revokeSpy = vi
      .spyOn(URL, 'revokeObjectURL')
      .mockImplementation(() => undefined)
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('loads an authenticated blob into objectUrl and revokes previous URLs on replacement and unmount', async () => {
    const blobs = [new Blob(['first']), new Blob(['second'])]
    let index = 0
    const fetcher = vi.fn(() => Promise.resolve(blobs[index++] ?? null))

    let state!: ReturnType<typeof useAuthenticatedAsset>
    const Host = defineComponent({
      setup() {
        state = useAuthenticatedAsset(fetcher)
        return () => null
      },
    })

    const wrapper = mount(Host)
    await flushPromises()

    expect(createSpy).toHaveBeenCalledTimes(1)
    expect(state.objectUrl.value).toBe('blob:portal-asset-1')
    expect(state.loading.value).toBe(false)
    expect(state.error.value).toBeNull()

    await state.reload()
    expect(revokeSpy).toHaveBeenCalledWith('blob:portal-asset-1')
    expect(state.objectUrl.value).toBe('blob:portal-asset-2')

    wrapper.unmount()
    expect(revokeSpy).toHaveBeenCalledWith('blob:portal-asset-2')
    expect(state.objectUrl.value).toBeNull()
  })

  it('revokes existing objectUrl when reload returns null or rejects', async () => {
    const fetcher = vi
      .fn<() => Promise<Blob | null>>()
      .mockResolvedValueOnce(new Blob(['img']))
      .mockResolvedValueOnce(null)
      .mockResolvedValueOnce(new Blob(['img2']))
      .mockRejectedValueOnce(new Error('network fail'))

    const scope = effectScope()
    const state = scope.run(() => useAuthenticatedAsset(fetcher))
    if (!state) throw new Error('scope failed to create state')
    await flushPromises()

    expect(state.objectUrl.value).toBe('blob:portal-asset-1')

    await state.reload()
    expect(revokeSpy).toHaveBeenCalledWith('blob:portal-asset-1')
    expect(state.objectUrl.value).toBeNull()
    expect(state.error.value).toBeNull()

    await state.reload()
    expect(state.objectUrl.value).toBe('blob:portal-asset-2')

    await state.reload()
    expect(revokeSpy).toHaveBeenCalledWith('blob:portal-asset-2')
    expect(state.objectUrl.value).toBeNull()
    expect(state.error.value).toBeInstanceOf(Error)

    scope.stop()
  })

  it('ignores stale out-of-order responses, clear cancellations, and disposed scopes', async () => {
    let resolveFirst!: (value: Blob | null) => void
    let resolveSecond!: (value: Blob | null) => void
    let resolveThird!: (value: Blob | null) => void

    const fetcher = vi
      .fn<() => Promise<Blob | null>>()
      .mockImplementationOnce(
        () =>
          new Promise<Blob | null>((resolve) => {
            resolveFirst = resolve
          }),
      )
      .mockImplementationOnce(
        () =>
          new Promise<Blob | null>((resolve) => {
            resolveSecond = resolve
          }),
      )
      .mockImplementationOnce(
        () =>
          new Promise<Blob | null>((resolve) => {
            resolveThird = resolve
          }),
      )

    const scope = effectScope()
    const state = scope.run(() => useAuthenticatedAsset(fetcher))
    if (!state) throw new Error('scope failed to create state')

    const secondPromise = state.reload()
    resolveSecond(new Blob(['newer']))
    await secondPromise

    expect(state.objectUrl.value).toBe('blob:portal-asset-1')

    resolveFirst(new Blob(['stale']))
    await flushPromises()

    expect(createSpy).toHaveBeenCalledTimes(1)
    expect(state.objectUrl.value).toBe('blob:portal-asset-1')

    const thirdPromise = state.reload()
    state.clear()
    expect(revokeSpy).toHaveBeenCalledWith('blob:portal-asset-1')
    expect(state.objectUrl.value).toBeNull()
    expect(state.loading.value).toBe(false)

    resolveThird(new Blob(['cancelled']))
    await thirdPromise
    expect(createSpy).toHaveBeenCalledTimes(1)
    expect(state.objectUrl.value).toBeNull()

    scope.stop()
    expect(await state.reload()).toBeNull()
    expect(fetcher).toHaveBeenCalledTimes(3)
  })

  it('defers initial fetch when immediate is false', async () => {
    const fetcher = vi.fn(() => Promise.resolve(new Blob(['lazy'])))
    const scope = effectScope()
    const state = scope.run(() =>
      useAuthenticatedAsset(fetcher, { immediate: false }),
    )
    if (!state) throw new Error('scope failed to create state')

    expect(fetcher).not.toHaveBeenCalled()
    expect(state.objectUrl.value).toBeNull()

    await state.reload()
    expect(fetcher).toHaveBeenCalledTimes(1)
    expect(state.objectUrl.value).toBe('blob:portal-asset-1')

    scope.stop()
  })
})
