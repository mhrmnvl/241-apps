// @vitest-environment happy-dom
import { expect, it } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '../stores/authStore'
import { recordRouteAccess } from './index'

it('records where each kind of user lands per guarded route', async () => {
  const component = () => Promise.reject(new Error('must not load'))
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/open', component },
      { path: '/login', name: 'login', component, meta: { guestOnly: true } },
      {
        path: '/items/:id(\\d+)',
        name: 'item',
        component,
        meta: { requiresAuth: true, requiredAnyPermission: ['a.read', 'b'] },
      },
      { path: '/c', component, meta: { requiredPermission: 'c.read' } },
      { path: '/:pathMatch(.*)*', name: 'not-found', component },
    ],
  })
  router.beforeEach((to) => {
    const user = useAuthStore().user
    if (!to.meta.requiresAuth || user?.permissions?.length) return true
    return user ? { name: 'not-found' } : { name: 'login' }
  })

  const access = await recordRouteAccess(router)

  expect(Object.keys(access).sort()).toEqual(['/c', '/items/1', '/login'])
  expect(access['/items/1']).toEqual({
    'no session': 'login /login',
    'no permission': 'not-found /',
    'a.read': 'item /items/1',
    b: 'item /items/1',
    'unrelated c.read': 'item /items/1',
  })
})
