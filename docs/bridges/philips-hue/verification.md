# Readiness verification

## Rust replacement and rollback

On 2026-12-01, an isolated Mosquitto and Hue API fixture passed a sequential Node → Rust → Node replacement with the same broker client ID and read-only YAML mount. Each step had one command consumer, returned HTTP 200 on `/health` and `/readyz`, discovered lights, and accepted a light-state command. The Rust image also passed instance isolation, CORS preflight, and broker loss and recovery.

- Reference image: `sha256:024af5176b29067dff39b65d07a15d901b8940bc55392cf6630137c87f969f1e`
- Rust image: `sha256:3eb57e9dded91968ebb7235a72424c61e4f2dc18d39529d215a2237077f4bb56`

The fixture used synthetic devices and credentials. No physical devices or production services were changed.

## Historical Node verification

Verified locally on 2026-11-09. Public deployments remain pending the user’s merge approval.

## Checks

| Command | Result |
| --- | --- |
| `pnpm lint` | Passed |
| `pnpm typecheck` | Passed |
| `pnpm test` | Passed |
| `pnpm build` | Passed |
| `pnpm docs:build` | Passed |

Spec Kit 1.3.2 manifest hashes, nine Codex skills, Bash syntax and explicit feature prerequisites passed. Disposable setup smoke tests cover legacy TypeScript, modern TypeScript, Rust and the website. Generated tooling is excluded from application lint, not product source.

The VitePress build and internal file/asset references passed. Direct configuration routes and logos were checked in the local browser for all eight documentation sites. Pages PR builds cannot deploy; deployment is guarded to the default branch. Live HTTP/CSS/JS verification remains pending merge.

## Review boundaries

Runtime source, MQTT contracts and container coordinates are unchanged. Existing licenses and vendored notices are preserved. The shared organization audit records dependency advisory counts and limitations; this scoped review is not a complete security or redistribution-license certification.
