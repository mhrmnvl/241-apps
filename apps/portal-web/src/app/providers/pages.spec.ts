// @vitest-environment happy-dom
import { testEveryPage } from '@mts241alikhlash/platform/app/testing'
import router from './router'

testEveryPage(router, {
  toastIsEnough: [
    '/admin/content/new/:type',
    '/admin/pages/new',
    '/admin/agenda/new',
    '/admin/gallery/new',
    '/admin/stories/new',
    '/admin/works/new',
    '/admin/employee-messages/new',
  ],
})
