import { describe, expect, test } from 'bun:test'
import {
  localDatabase,
  neededServices,
  selectApps,
  withSecrets,
} from './dev.mjs'

describe('selectApps', () => {
  test('adds the app that people sign in to', () => {
    expect(selectApps(['library'])).toEqual(['library', 'account'])
    expect(selectApps(['account'])).toEqual(['account'])
  })

  test('explains itself without a known app', () => {
    expect(() => selectApps([])).toThrow('usage')
    expect(() => selectApps(['library', 'nothing'])).toThrow('usage')
  })
})

test('starts the services that the services themselves call', () => {
  const calls = {
    identity: {},
    library: {
      STUDENT_SERVICE_URL: 'http://127.0.0.1:3900',
      ADMISSION_SERVICE_URL: '',
      HR_SERVICE_URL: 'http://127.0.0.1:3800',
    },
    student: { ASSESSMENT_SERVICE_URL: 'http://127.0.0.1:4000' },
    assessment: { STUDENT_SERVICE_URL: 'http://127.0.0.1:3900' },
  }
  expect(neededServices(['library'], (service) => calls[service])).toEqual([
    'identity',
    'library',
    'student',
    'assessment',
  ])
})

test('fills only the empty secrets that a service names', () => {
  const secrets = { JWT_SECRET: 'new', PROVISIONING_SERVICE_TOKEN: 'token' }
  expect(
    withSecrets({ PORT: '1', PROVISIONING_SERVICE_TOKEN: '', HD: '' }, secrets),
  ).toEqual({ PORT: '1', PROVISIONING_SERVICE_TOKEN: 'token', HD: '' })
  expect(withSecrets({ JWT_SECRET: 'own' }, secrets)).toEqual({
    JWT_SECRET: 'own',
  })
})

test('touches only a database on this computer', () => {
  expect(localDatabase('postgresql://u:p@127.0.0.1:5433/exam_dev')).toEqual({
    name: 'exam_dev',
    server: 'postgresql://u:p@127.0.0.1:5433/postgres',
  })
  expect(() => localDatabase('postgresql://u:p@example.org/exam')).toThrow(
    'example.org is not a local database',
  )
})
