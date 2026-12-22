#!/usr/bin/env node
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { matchProblems, runSourceCheck } from './source-files.mjs'

const RULES = [
  [
    /\bcomponent:\s*[A-Za-z_$][\w$.]*\s*(?=[,}\n])/g,
    'route component must be lazy: () => import(...)',
  ],
  [
    /\bcomponents:\s*\{[^}]*?:\s*[A-Za-z_$][\w$.]*\s*(?=[,}\n])/g,
    'route components must be lazy: () => import(...)',
  ],
  [
    /^[ \t]*import\s+(?!type\b)[^'"();]*?['"][^'"]+\.vue['"]/gm,
    'router files must not import .vue files statically',
  ],
]

function createsRoutes(file, source) {
  return (
    path.basename(file) === 'routes.ts' ||
    /\b(RouteRecordRaw|createRouter)\b/.test(source)
  )
}

export function routeStyleProblems(file, source) {
  if (!createsRoutes(file, source)) return []
  return matchProblems(file, source, RULES)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await runSourceCheck({
    label: 'route style',
    pattern: /(?<!\.spec|\.test|\.d)\.ts$/,
    problemsIn: routeStyleProblems,
  })
}
