// @vitest-environment happy-dom
import { testEveryPage } from '@mts241alikhlash/platform/app/testing'
import router from './router'

testEveryPage(router, {
  toastIsEnough: [
    '/academic/education-calendar/manage/create',
    '/student/create',
  ],
})
