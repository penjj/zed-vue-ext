import { defineConfig } from 'tsdown'

export default defineConfig({
  entry: ['src/index.ts'],
  format: ['cjs'],
  target: 'node18',
  platform: 'node',
  clean: true,
  dts: false,
  shims: true,
  deps: {
    alwaysBundle: [/@volar\//, /@vue\//, /volar-service-typescript/],
  },
  external: [
    'vscode-json-languageservice',
    'vscode-css-languageservice',
    'vscode-html-languageservice',
  ],
})
