// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import UnsavedChangesDialog from './UnsavedChangesDialog.vue'

async function openPage(hasChanges: boolean) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/form',
        component: defineComponent(
          () => () => h('main', h(UnsavedChangesDialog, { hasChanges })),
        ),
      },
      { path: '/list', component: { template: '<p>Daftar</p>' } },
    ],
  })
  await router.push('/form')
  mount(RouterView, { global: { plugins: [router] }, attachTo: document.body })
  await flushPromises()
  return router
}

const dialog = () => document.querySelector('[role="alertdialog"]')
async function press(label: string) {
  ;[...dialog()!.querySelectorAll('button')]
    .find((item) => item.textContent?.trim() === label)!
    .click()
  await flushPromises()
}

describe('UnsavedChangesDialog', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('leaves at once when nothing changed', async () => {
    const router = await openPage(false)
    await router.push('/list')
    expect(router.currentRoute.value.path).toBe('/list')
  })

  it('stays on the page until leaving is confirmed', async () => {
    const router = await openPage(true)
    void router.push('/list')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/form')
    await press('Batal')
    expect(router.currentRoute.value.path).toBe('/form')
    expect(dialog()).toBeNull()

    void router.push('/list')
    await flushPromises()
    await press('Tinggalkan')
    expect(router.currentRoute.value.path).toBe('/list')
  })
})
