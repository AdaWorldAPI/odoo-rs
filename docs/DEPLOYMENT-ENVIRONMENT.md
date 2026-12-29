# od-server deployment environment (names only)

Railway project `adarail_mcp`, service `odoo-rs`, environment `cubus`
(`odoo-rs-cubus.up.railway.app`). Inventory made on 2026-12-14 from the service
config (variable names only), `railway.toml`, the `Dockerfile` and the code at
main `ca4133c`. No value is recorded here or anywhere else.

## Runtime: what the server reads

| Variable | Read at | Purpose |
|---|---|---|
| `PORT` | `crates/od-server/src/main.rs` (`main`) | bind address; injected by Railway |
| `STORAGE_BACKEND` | `main.rs` (`storage_backend`) | reported on `/` and `/health` only |
| `OD_CODEGEN` | `main.rs` (`codegen_bin`) | optional path to `od-codegen`; the image puts it on `PATH` |
| `PATH` | `main.rs` (`run_codegen_with`) | the only variable passed to the codegen subprocess (#70) |

`od-web` is a service of its own with its own variables ([WEB.md](WEB.md)).

The server reads no other variable. Railway-managed variables (`RAILWAY_*`)
are injected by the platform; the server does not read them. The image ships
two binaries, `od-server` and `od-codegen`. `od-ore-harvest` reads `ODOO_SRC`,
but it is not in the image.

## Build time: what the build reads

`railway.toml` selects the Dockerfile builder. The `Dockerfile` declares no
`ARG`. A Railway Docker build only passes service variables that the
Dockerfile declares as `ARG`, so **no service variable reaches the build**.

The build fetches git dependencies over HTTPS:
- Direct: `AdaWorldAPI/{OGAR, lance-graph, ruff, a2ui-rs}`. All four are public.
- Transitive: `ndarray` (public) and two more through `ogar-auth` / `ogar-oidc`: `AdaWorldAPI/password-hashes` and `AdaWorldAPI/elliptic-curves`.
  - This session cannot read those two repositories' visibility.
  - Deploys that include them (#69 onward) build successfully with no variable available to the build, so they are fetched without credentials.

Conclusion: neither build nor runtime needs any credential.

## Attached but unused

The service has about 100 further variables attached, read by neither the
build nor the server. By name, grouped:

- source-control tokens: `GITHUB_PAT`, `GITHUB_TOKEN`
- cloud keys: `AWS_ACCESS_KEY_ID2`, `AWS_SECRET_ACCESS_KEY2`
- databases and caches: `DATABASE_URL`, `DB_POSTGRESDB_*`, `DB_TYPE`, `REDIS*`, `UPSTASH_*`, `NEO4J_*`, `LANCE_DB_PATH`
- identity and Microsoft 365: `MICROSOFT_CLIENT_ID`, `MICROSOFT_CLIENT_SECRET`, `MICROSOFT_TENANT_ID`, `OAUTH_BASE`, `ONEDRIVE_*`, `SHAREPOINT_*`
- other services: `ADA_*`, `CREWAI_STACK_URL`, `Cursor_API`, `ELEVENLABS_TOKEN`, `HUGGINGFACE_TOKEN`, `JINA_API_KEY`, `MCP_URL`, `N8N_*`, `OPENAI_API`, `OP_ALLOW_ANONYMOUS`, `POINT_UPSTREAM`, `QSTASH_*`, `WEBHOOK_BASE_URL`, `WEBHOOK_URL`

Since #70, none of them reaches the codegen subprocess. The server process
still holds them. They appear to be project-level shared variables, so
detaching them is an operator decision that also concerns the project's other
services. This repository does not change them.

## Intended state

`PORT`, `STORAGE_BACKEND`, optionally `OD_CODEGEN`, and Railway's own
variables. Nothing else, at build or at run time.
