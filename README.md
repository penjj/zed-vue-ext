# Vue Standalone for Zed

Vue language support for [Zed](https://zed.dev) using a **standalone Volar server** — no external tsserver required.

> Forked from [zed-industries/vue](https://github.com/zed-industries/vue).
> Uses Volar's standalone mode to run TypeScript intelligence in-process.

## Installation

### From Source

```sh
git clone https://github.com/penjj/zed-vue-ext
cd zed-vue-ext/server
pnpm install
pnpm build
cd ..
```

Then in Zed: `Cmd+Shift+P` → `zed: install dev extension` → select the `zed-vue-ext` directory. Restart Zed.

## Why Standalone?

The official Vue extension delegates TypeScript work (hover, completion, go-to-definition)
to an external `tsserver` process, which does not work correctly in Zed.

This extension uses Volar's **standalone mode** — a complete TypeScript language service
runs in-process, so all features work on `.vue` files out of the box.

## Development

### Prerequisites

- [Rust](https://www.rust-lang.org/) (via rustup)
- [Node.js](https://nodejs.org/) >= 18
- [pnpm](https://pnpm.io/) >= 10

### Build

```sh
cd server && pnpm install && pnpm build    # Build the TypeScript server
cargo build --release --target wasm32-unknown-unknown  # Build the WASM extension
```

## Settings

Same as the official extension. Configure under `lsp.vue-standalone`:

```json
{
  "lsp": {
    "vue-standalone": {
      "settings": {
        "vue.inlayHints.inlineHandlerLeading": true,
        "vue.inlayHints.missingProps": true,
        "vue.inlayHints.optionsWrapper": true,
        "vue.inlayHints.vBindShorthand": true
      }
    }
  }
}
```

## License

Apache-2.0
