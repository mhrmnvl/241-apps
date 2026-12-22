#!/usr/bin/env bun
import { existsSync, readdirSync } from 'node:fs'

const GLOBAL =
  /^(packages\/|contracts\/|package\.json$|bun\.lock$|bunfig\.toml$|\.prettierrc$|\.prettierignore$|scripts\/[^/]*\.mjs$|\.github\/workflows\/validate\.yml$)/

export function discoverApps(root = process.cwd()) {
  return readdirSync(`${root}/apps`, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && entry.name.endsWith('-web'))
    .map((entry) => entry.name)
    .filter((name) => existsSync(`${root}/apps/${name}/package.json`))
    .sort()
}

export function affectedApps(changedPaths, allApps) {
  const paths = changedPaths.map((file) => file.replace(/^"/, ''))
  const everything = paths.some((file) => GLOBAL.test(file))
  return allApps
    .filter(
      (app) =>
        everything || paths.some((file) => file.startsWith(`apps/${app}/`)),
    )
    .sort()
}

if (import.meta.main) {
  const apps = discoverApps()
  const result = process.argv.includes('--all')
    ? apps
    : affectedApps((await Bun.stdin.text()).split('\n'), apps)
  console.log(JSON.stringify(result))
}
