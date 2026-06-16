# AdonisJS Routes Goto for Zed

Zed extension wrapper for AdonisJS route tuple Go to Definition.

This extension starts the `adonisjs-routes-goto-ls` language server over stdio and lets Zed use it for TypeScript and JavaScript route files.

## What It Supports

```ts
import UsersController from "#controllers/users_controller";

const LazyUsersController = () => import("#controllers/users_controller");

router.get("/users", [UsersController, "index"]);
router.get("/users/:id", [LazyUsersController, "show"]);
```

- Controller identifiers jump to the controller file.
- Method strings jump to the matching controller method, property handler, or exported function.
- The extension does not provide completion, hover, diagnostics, formatting, rename, references, or TypeScript language features.

## Requirements

Install the language server binary first:

```sh
npm install -g @wjchoi87/adonisjs-routes-goto-ls
which adonisjs-routes-goto-ls
```

For local development before the LSP package is published:

```sh
npm install -g ../adonisjs-routes-goto-ls
```

## Development

Install this directory as a Zed dev extension:

```text
/Users/wjchoi/workspace/zed-adonisjs-routes-goto-extension
```

Verify the Rust wrapper:

```sh
cargo fmt -- --check
cargo check
```
