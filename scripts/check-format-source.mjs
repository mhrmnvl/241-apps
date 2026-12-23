#!/usr/bin/env node
import { fileURLToPath } from 'node:url'
import { matchProblems, runSourceCheck } from './source-files.mjs'

const FORMAT_MODULE = 'packages/web-shared/src/utils/format.ts'

const RULES = [
  [
    /\bIntl\.(?!Collator\b)\w+|\.toLocale(?:Date|Time)?String\(/g,
    `use the helpers in ${FORMAT_MODULE}`,
  ],
]

export function formatSourceProblems(file, source) {
  return file === FORMAT_MODULE ? [] : matchProblems(file, source, RULES)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await runSourceCheck({
    label: 'format source',
    pattern: /(?<!\.spec|\.test|\.d)\.(?:ts|vue)$/,
    problemsIn: formatSourceProblems,
  })
}
