import { existsSync } from 'node:fs'
import { mkdir, readdir, readFile, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import openapiTS, { COMMENT_HEADER, astToString } from 'openapi-typescript'

const root = path.dirname(path.dirname(fileURLToPath(import.meta.url)))
const contractsRoot = path.join(root, 'contracts')
const packagesRoot = path.join(root, 'packages')
const check = process.argv.includes('--check')

const tsconfig = `{
  "extends": "@mts241alikhlash/typescript-config/library.json",
  "include": ["src/**/*.ts"]
}
`

const client = `import createClient from 'openapi-fetch'
import type { paths } from './generated.js'

export type ApiClientOptions = {
  baseUrl: string
  fetch?: typeof globalThis.fetch
  headers?: HeadersInit
}

export function createApiClient({
  baseUrl,
  fetch,
  headers,
}: ApiClientOptions) {
  return createClient<paths>({
    baseUrl,
    ...(fetch ? { fetch } : {}),
    headers,
  })
}
`

const index = `export { createApiClient } from './client.js'
export type { ApiClientOptions } from './client.js'
export type { components, operations, paths } from './generated.js'
`

async function same(pathname, expected) {
  return (await readFile(pathname, 'utf8').catch(() => null)) === expected
}

async function writeOrCheck(pathname, contents) {
  if (check) {
    if (!(await same(pathname, contents))) {
      throw new Error(`stale generated file: ${path.relative(root, pathname)}`)
    }
    return
  }
  await writeFile(pathname, contents, 'utf8')
}

const entries = await readdir(contractsRoot, { withFileTypes: true })
const services = entries
  .filter((entry) => entry.isDirectory())
  .map((entry) => entry.name)
  .filter((name) => existsSync(path.join(contractsRoot, name, 'openapi.json')))
  .sort()

for (const service of services) {
  const packageDir = path.join(packagesRoot, `${service}-api`)
  const contract = path.join(contractsRoot, service, 'openapi.json')
  const generatedDir = path.join(packageDir, 'src')
  const generated = path.join(generatedDir, 'generated.ts')
  await mkdir(generatedDir, { recursive: true })

  const schema = JSON.parse(await readFile(contract, 'utf8'))
  const version = schema?.info?.version ?? '0.1.0'
  const pkgPath = path.join(packageDir, 'package.json')
  const pkgJson = `${JSON.stringify(
    {
      name: `@mts241alikhlash/${service}-api`,
      version,
      private: true,
      type: 'module',
      exports: {
        '.': {
          types: './src/index.ts',
          import: './src/index.ts',
          default: './src/index.ts',
        },
      },
      scripts: {
        typecheck: 'tsc --noEmit -p tsconfig.json',
      },
      dependencies: {
        'openapi-fetch': 'catalog:',
      },
      devDependencies: {
        '@mts241alikhlash/typescript-config': 'workspace:*',
        typescript: 'catalog:',
      },
    },
    null,
    2,
  )}\n`

  const generatedContents = `${COMMENT_HEADER}${astToString(
    await openapiTS(schema, { alphabetize: true, cwd: root }),
  )}`

  await writeOrCheck(pkgPath, pkgJson)
  await writeOrCheck(generated, generatedContents)
  await writeOrCheck(path.join(generatedDir, 'client.ts'), client)
  await writeOrCheck(path.join(generatedDir, 'index.ts'), index)
  await writeOrCheck(path.join(packageDir, 'tsconfig.json'), tsconfig)

  console.log(
    `${check ? 'client current' : 'client written'}: @mts241alikhlash/${service}-api@${version}`,
  )
}
