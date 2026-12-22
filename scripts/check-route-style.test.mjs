import { describe, expect, test } from 'bun:test'
import { routeStyleProblems } from './check-route-style.mjs'

const router = (body) =>
  `import type { RouteRecordRaw } from 'vue-router'\n${body}`

describe('routeStyleProblems', () => {
  test.each([
    [
      'identifier component',
      "export const r: RouteRecordRaw = { path: '/', component: HomeView }",
    ],
    [
      'shorthand in components map',
      "export const r: RouteRecordRaw = { path: '/', components: { default: HomeView } }",
    ],
    [
      'static view import',
      "import HomeView from './HomeView.vue'\nexport const r: RouteRecordRaw[] = []",
    ],
    [
      'multi-line static import',
      "import {\n  a,\n} from './HomeView.vue'\nexport const r: RouteRecordRaw[] = []",
    ],
  ])('rejects %s', (_, body) => {
    expect(
      routeStyleProblems('routes.ts', router(body)).length,
    ).toBeGreaterThan(0)
  })

  test.each([
    [
      'lazy component',
      "const r = { component: () => import('./HomeView.vue') }",
    ],
    [
      'wrapped lazy component',
      "const r = { component: sebGated(() => import('./HomeView.vue')) }",
    ],
    ['shell helper', 'const r = appShellRoute([...homeRoutes])'],
    ['type import', "import type Home from './HomeView.vue'"],
  ])('accepts %s', (_, body) => {
    expect(routeStyleProblems('routes.ts', router(body))).toEqual([])
  })

  test('ignores files that create no routes', () => {
    expect(
      routeStyleProblems(
        'documents/index.ts',
        "import A from './A.vue'\nconst d = { component: A }",
      ),
    ).toEqual([])
  })
})
