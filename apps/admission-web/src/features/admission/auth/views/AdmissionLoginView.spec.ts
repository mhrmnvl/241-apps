// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createTestPlugins } from '@/test/testUtils'
import * as referenceApi from '../../shared/api/referenceApi'
import SignUpDialog from '../components/SignUpDialog.vue'
import AdmissionLoginView from './AdmissionLoginView.vue'

describe('AdmissionLoginView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(referenceApi, 'getGrades').mockResolvedValue([
      { id: 'g7', level: 7, name: 'Kelas 7' },
    ])
  })

  it('opens SignUpDialog when query signup=1 is present and strips the query param', async () => {
    const { plugins, router } = createTestPlugins({
      routes: [
        {
          path: '/login',
          name: 'login',
          component: AdmissionLoginView,
        },
      ],
    })
    await router!.push('/login?signup=1')
    await router!.isReady()

    const wrapper = mount(AdmissionLoginView, {
      global: {
        plugins,
        stubs: {
          LoginView: { template: '<div data-test="login-view" />' },
          SignUpDialog: true,
        },
      },
    })
    await flushPromises()

    expect(wrapper.getComponent(SignUpDialog).props('modelValue')).toBe(true)
    expect(router!.currentRoute.value.query.signup).toBeUndefined()
    wrapper.unmount()
  })

  it('keeps SignUpDialog closed when visiting /login without signup=1', async () => {
    const { plugins, router } = createTestPlugins({
      routes: [
        {
          path: '/login',
          name: 'login',
          component: AdmissionLoginView,
        },
      ],
    })
    await router!.push('/login')
    await router!.isReady()

    const wrapper = mount(AdmissionLoginView, {
      global: {
        plugins,
        stubs: {
          LoginView: { template: '<div data-test="login-view" />' },
          SignUpDialog: true,
        },
      },
    })
    await flushPromises()

    expect(wrapper.getComponent(SignUpDialog).props('modelValue')).toBe(false)
    wrapper.unmount()
  })
})
