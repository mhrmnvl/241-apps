import path from 'node:path'
import catalog from '../../../services/identity-service/catalog/default_roles.json' with { type: 'json' }

const FOLDER = path.resolve(import.meta.dirname, '..')
const OUTSIDE_STAFF = new Set(['STUDENT', 'APPLICANT', 'PARENT'])

export const ACCOUNTS_FILE = path.join(FOLDER, '.env.e2e')

export const ROLES = catalog.roles
  .filter(({ code, isBreakGlass }) => !isBreakGlass && !OUTSIDE_STAFF.has(code))
  .map(({ code, name }) => ({ code, name }))

export function loginOf(role: string): string {
  return `e2e.${role.toLowerCase().replaceAll('_', '.')}`
}

export function sessionOf(role: string): string {
  return path.join(FOLDER, '.auth', `${role}.json`)
}

export function accountPassword(): string {
  const password = process.env.E2E_PASSWORD
  if (!password)
    throw new Error('No test accounts yet: run "bun run accounts" once')
  return password
}
