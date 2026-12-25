import { expect, it } from 'vitest'
import { authConfig, configureAuth } from './config'

it('shows the name of the app on the sign-in page', () => {
  configureAuth({ ssoApp: 'employee' })

  expect(authConfig.value).toMatchObject({
    appTitle: 'Kepegawaian',
    logoAlt: 'Logo Kepegawaian',
    loginTitle: 'Masuk ke Kepegawaian',
  })
})
