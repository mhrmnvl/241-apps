#!/usr/bin/env node
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { matchProblems, runSourceCheck } from './source-files.mjs'

const STATIC_VIEW = [
  [
    /^[ \t]*import\s+(?!type\b)[^'"();]*?['"][^'"]+\.vue['"]/gm,
    'router files must not import .vue files statically',
  ],
]
const EAGER = 'route component must be lazy: () => import(...)'
const COMPONENT_VALUE = /(?<![\w$.])(['"]?)component\1\s*:\s*/g
const COMPONENT_SHORTHAND = /(?<=[{,]\s*)component(?=\s*[,}])/g
const COMPONENTS_MAP = /(?<![\w$.])(['"]?)components\1\s*:\s*\{([^{}]*)\}/g
const MAP_VALUE = /(?:^|,)\s*(?:[\w$]+|'[^']*'|"[^"]*")\s*(?::\s*|(?=,|$))/g
const LAZY_NAME =
  /\bconst\s+([\w$]+)\s*(?::[^=]+)?=\s*(?:async\s*)?\(\)\s*=>\s*(?:\{|import\()/g

function namesEagerView(expression, lazyNames) {
  const text = expression.replace(/^[\s(]+/, '')
  const name = /^[A-Za-z_$][\w$.]*/.exec(text)?.[0]
  if (!name || name === 'async' || name === 'function') return false
  const rest = text.slice(name.length).trimStart()
  if (rest.startsWith('=>')) return false
  if (rest.startsWith('('))
    return !rest.startsWith('()') && namesEagerView(rest.slice(1), lazyNames)
  return !lazyNames.has(name)
}

function eagerComponents(file, source) {
  const lazyNames = new Set(
    [...source.matchAll(LAZY_NAME)].map(([, name]) => name),
  )
  const eager = (start) => namesEagerView(source.slice(start), lazyNames)
  const found = []
  for (const match of source.matchAll(COMPONENT_VALUE)) {
    if (eager(match.index + match[0].length)) found.push(match.index)
  }
  for (const match of source.matchAll(COMPONENT_SHORTHAND)) {
    if (!lazyNames.has('component')) found.push(match.index)
  }
  for (const match of source.matchAll(COMPONENTS_MAP)) {
    const start = match.index + match[0].lastIndexOf(match[2])
    for (const entry of match[2].matchAll(MAP_VALUE)) {
      const shorthand = !entry[0].includes(':')
      const at = shorthand ? entry.index : entry.index + entry[0].length
      const from = shorthand ? at + entry[0].search(/[\w$'"]/) : at
      if (eager(start + from)) found.push(start + from)
    }
  }
  return found.map((index) => {
    const line = source.slice(0, index).split('\n').length
    return `${file}:${line}: ${EAGER}`
  })
}

function createsRoutes(file, source) {
  return (
    /routes\.ts$/i.test(path.basename(file)) ||
    /\b(RouteRecordRaw|createRouter)\b/.test(source)
  )
}

export function routeStyleProblems(file, source) {
  if (!createsRoutes(file, source)) return []
  return [
    ...matchProblems(file, source, STATIC_VIEW),
    ...eagerComponents(file, source),
  ]
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await runSourceCheck({
    label: 'route style',
    pattern: /(?<!\.spec|\.test|\.d)\.ts$/,
    problemsIn: routeStyleProblems,
  })
}
