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
    ['cast', "const r = { path: '/', component: Page as Component }"],
    ['wrapped identifier', "const r = { path: '/', component: markRaw(Page) }"],
    [
      'identifier inside two wrappers',
      "const r = { path: '/', component: withLayout(markRaw(Page), 1) }",
    ],
    [
      'cast in brackets',
      "const r = { component: (Page as Component), path: '' }",
    ],
    ['shorthand key', "const r = { path: '/', component }"],
    ['shorthand key first', "const r = { component, path: '/' }"],
    ['quoted key', "const r = { path: '/', 'component': Page }"],
    ['double-quoted key', 'const r = { path: "/", "component": Page }'],
    [
      'named view cast',
      'const r = { components: { default: Page as Component } }',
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
    [
      'lazy component with a cast',
      "const r = { component: (() => import('./HomeView.vue')) as Component }",
    ],
    [
      'lazy component in two wrappers',
      "const r = { component: gated(named(() => import('./HomeView.vue'))) }",
    ],
    [
      'shorthand key of a lazy component',
      "const component = () => import('./HomeView.vue')\nconst r = { path: '/', component }",
    ],
    [
      'lazy component behind a name',
      "const Home: Loader = () =>\n  import('./HomeView.vue')\nconst r = { path: '/', component: Home as Component }",
    ],
    [
      'quoted key of a lazy component',
      "const r = { 'component': () => import('./HomeView.vue') }",
    ],
    ['shell helper', 'const r = appShellRoute([...homeRoutes])'],
    ['type import', "import type Home from './HomeView.vue'"],
  ])('accepts %s', (_, body) => {
    expect(routeStyleProblems('routes.ts', router(body))).toEqual([])
  })

  test('reads a route list that never names the route type', () => {
    expect(
      routeStyleProblems(
        'features/bills/billRoutes.ts',
        "export const billRoutes = [{ path: '/', component: Page }]",
      ).length,
    ).toBeGreaterThan(0)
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
