#!/usr/bin/env node
import { fileURLToPath } from 'node:url'
import { matchProblems, runSourceCheck } from './source-files.mjs'

const LARGE = '(?:2[1-9]|[3-9]\\d|\\d{3,}|\\d+_\\d+)\\b'
const FINANCE_PICKER = /search(?:Students|Applicants)\(\{ limit: 1000 \}\)/g

const RULES = [
  [
    new RegExp(`\\blimit: ${LARGE}`, 'g'),
    'load every row with fetchAllPages, or ask for at most 20',
  ],
  [
    /\b\w*(?:pageSize|limit)(?: = ref(?:<number>)?\(|\.value = )\d+/gi,
    'start tables at PAGINATION.DEFAULT_PAGE_SIZE',
  ],
  [
    /useQueryState(?:<number>)?\(\s*'(?:limit|pageSize)',\s*(?:queryInt\(\d+|\{[^}]*\bdefault(?:Value)?: \d+)/g,
    'start tables at PAGINATION.DEFAULT_PAGE_SIZE',
  ],
  [
    /:page-size="\d+"/g,
    'use the default page size, or hide-pagination to show every row',
  ],
  [
    /:hide-pagination="[^"]*(?:[<>]|===)[^"]*"/g,
    'DataTable decides when its pager shows',
  ],
]

export function listLimitProblems(file, source) {
  const checked = file.startsWith('apps/finance-web/')
    ? source.replace(FINANCE_PICKER, '')
    : source
  return matchProblems(file, checked, RULES)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await runSourceCheck({
    label: 'list limits',
    pattern: /(?<!\.spec|\.test|\.d)\.(?:ts|vue)$/,
    problemsIn: listLimitProblems,
  })
}
