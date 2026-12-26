import { readFileSync, readdirSync } from 'node:fs'
import { resolve } from 'node:path'

interface Schema {
  $ref?: string
  type?: string | string[]
  format?: string
  enum?: unknown[]
  properties?: Record<string, Schema>
  items?: Schema
  oneOf?: Schema[]
  allOf?: Schema[]
}

interface Operation {
  responses: Record<string, { content?: Record<string, { schema?: Schema }> }>
}

interface Contract {
  paths: Record<string, Record<string, Operation>>
  components?: { schemas?: Record<string, Schema> }
}

type SampleResponse = (method: string, path: string) => Response

export const REPOSITORY = resolve(import.meta.dirname, '../../../../../..')
const DEEPEST = 8
export const SAMPLE_ID = '00000000-0000-4000-8000-000000000001'
const STRINGS: Record<string, string> = {
  uuid: SAMPLE_ID,
  date: '2026-07-15',
  'date-time': '2026-07-15T01:00:00Z',
}

function sampleOf(
  schema: Schema,
  schemas: Record<string, Schema>,
  depth = 0,
): unknown {
  if (schema.$ref) {
    const name = schema.$ref.split('/').at(-1) ?? ''
    return sampleOf(schemas[name] ?? {}, schemas, depth + 1)
  }
  if (schema.enum) return schema.enum[0]
  if (schema.allOf) {
    return Object.fromEntries(
      schema.allOf.flatMap((part) =>
        Object.entries(sampleOf(part, schemas, depth) ?? {}),
      ),
    )
  }
  if (schema.oneOf) {
    const filled = schema.oneOf.find((option) => option.type !== 'null')
    return sampleOf(filled ?? {}, schemas, depth)
  }
  const type = [schema.type].flat().find((name) => name !== 'null')
  if (type === 'array') {
    return depth > DEEPEST ? [] : [sampleOf(schema.items ?? {}, schemas, depth)]
  }
  if (type === 'string') return STRINGS[schema.format ?? ''] ?? '07:30'
  if (type === 'boolean') return true
  if (type === 'integer' || type === 'number') return 1
  return Object.fromEntries(
    Object.entries(schema.properties ?? {}).map(([name, property]) => [
      name,
      sampleOf(property, schemas, depth + 1),
    ]),
  )
}

function toResponse(
  operation: Operation,
  schemas: Record<string, Schema>,
): Response {
  const status = Object.keys(operation.responses).find((code) =>
    code.startsWith('2'),
  )
  const content = operation.responses[status ?? '']?.content
  const schema = content?.['application/json']?.schema
  if (schema) return Response.json(sampleOf(schema, schemas))
  if (content) return new Response(new Blob(['sample']))
  return new Response(null, { status: 204 })
}

export function readSampleResponses(): SampleResponse {
  const operations = readdirSync(`${REPOSITORY}/contracts`).flatMap(
    (service) => {
      const contract = JSON.parse(
        readFileSync(`${REPOSITORY}/contracts/${service}/openapi.json`, 'utf8'),
      ) as Contract
      const schemas = contract.components?.schemas ?? {}
      return Object.entries(contract.paths).flatMap(([path, methods]) =>
        Object.entries(methods).map(([method, operation]) => ({
          method: method.toUpperCase(),
          fixed: !path.includes('{'),
          pattern: new RegExp(`^${path.replaceAll(/\{[^}]+\}/g, '[^/]+')}$`),
          operation,
          schemas,
        })),
      )
    },
  )
  operations.sort((a, b) => Number(b.fixed) - Number(a.fixed))
  return (method, path) => {
    const found = operations.find(
      (entry) => entry.method === method && entry.pattern.test(path),
    )
    if (!found) throw new Error(`No contract for ${method} ${path}`)
    return toResponse(found.operation, found.schemas)
  }
}
