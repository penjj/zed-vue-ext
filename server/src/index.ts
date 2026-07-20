/**
 * zed-vue-standalone — Standalone Volar LSP server for Zed.
 */

import { createConnection, createServer } from '@volar/language-server/node'
import { createTypeScriptProject } from '@volar/language-server/lib/project/typescriptProject'
import { createVueLanguagePlugin } from '@vue/language-core'
import { createVueLanguageServicePlugins } from '@vue/language-service'
import * as volarServiceTypescript from 'volar-service-typescript'

// Resolve node_modules from --node-modules=<path> arg.
// Avoids polluting NODE_PATH which would affect other language servers.
let nodeModulesDir = ''
for (const arg of process.argv) {
  if (arg.startsWith('--node-modules=')) {
    nodeModulesDir = arg.substring('--node-modules='.length)
    break
  }
}
if (nodeModulesDir) {
  const Module = require('module')
  if (Module.globalPaths) {
    Module.globalPaths.unshift(nodeModulesDir)
  }
}

let tsModule: any
for (const arg of process.argv) {
  if (arg.startsWith('--tsdk=')) {
    try {
      const tsPath = require.resolve('./typescript.js', { paths: [arg.substring('--tsdk='.length)] })
      tsModule = require(tsPath)
    } catch {}
    break
  }
}
if (!tsModule) tsModule = require('typescript')

const project = createTypeScriptProject(tsModule, undefined, async ({ sys }) => {
  const core = require('@vue/language-core')
  let compilerOptions = {}
  let vueOptions = {}
  try {
    const defaults = core.createParsedCommandLineByJson(tsModule, tsModule.sys, sys.getCurrentDirectory(), {})
    compilerOptions = defaults.options
    vueOptions = defaults.vueOptions
  } catch {}
  const languagePlugin = createVueLanguagePlugin(tsModule, compilerOptions, vueOptions, (id: string) => id)
  return {
    languagePlugins: [languagePlugin],
    setup({ language, project: proj }) {
      if (proj) (proj as Record<string, unknown>).__vue__ = { language }
    },
  }
})

function buildLanguageServicePlugins() {
  const plugins = createVueLanguageServicePlugins(tsModule)
  plugins.push(...volarServiceTypescript.create(tsModule, { disableAutoImportCache: true }))
  return plugins
}

function startServer() {
  const connection = createConnection()
  const server = createServer(connection)
  const plugins = buildLanguageServicePlugins()

  connection.onInitialize((params) => {
    const result = server.initialize(params, project, plugins)
    try {
      const pkg = require('../package.json')
      result.serverInfo = { name: `${pkg.name} (standalone)`, version: pkg.version }
    } catch {}
    return result
  })

  connection.onInitialized(() => server.initialized())
  connection.onShutdown(() => server.shutdown())
  connection.listen()
  return connection
}

if (process.argv.includes('--version')) {
  try {
    console.log(`${require('../package.json').version}-standalone`)
  } catch {
    console.log('0.1.0-standalone')
  }
  process.exit(0)
}

startServer()
