# small-data coding style guide

How code in this repository is laid out and written. If code and guide
disagree, fix one of them in the same change.

## Before every commit

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

All three must pass. Formatting is whatever `cargo fmt` produces; don't
hand-format around it. Tests need the local database running
(`docker compose up -d`).

## Project layout

```
askama.toml            template search path: src/routes
build.rs               rebuilds when migrations/ changes
compose.yaml           local development database
Dockerfile             production image
terraform/             Google Cloud deployment (see README.md, "Deploying")
.cargo/config.toml     DATABASE_URL for the local database
migrations/            SQL migrations, applied at startup
src/
  main.rs              startup only: read config, build the router, serve
  tls.rs               HTTPS certificate loading (see "Live updates")
  counter_store.rs     CounterStore: the counter in PostgreSQL or in memory
  db/
    mod.rs             connect() and the embedded migrations
    <table>.rs         every query on one table
  state.rs             AppState, shared by every request
  error.rs             AppError, returned by every fallible handler
  test_support.rs      helpers for route tests
  routes/
    mod.rs             merges every resource's router
    <resource>/
      mod.rs           router(), handlers, template structs
      *.html           this resource's templates
      tests.rs         this resource's tests
      ...              anything else only this resource uses (e.g. assets)
```

## Routes

### One directory per resource

Every route belongs to exactly one **resource**, and every resource has its
own directory under `src/routes/`.

- **The directory name is the URL's first path segment**, in snake_case:
  `/tickets`, `/tickets/{id}` and `/tickets/{id}/edit` all live in
  `src/routes/tickets/`. The one exception is `/`, which lives in `home/`.
- **Everything the resource needs lives in its directory**: handlers,
  templates, tests, and files it serves. If only one resource uses it, it goes
  in that resource's directory.
- **When `mod.rs` grows too big to read comfortably**, split it into more files
  inside the same directory (e.g. `show.rs`, `edit.rs`), declared from
  `mod.rs`. Don't move code out of the directory.

### The module interface

Each resource's `mod.rs`:

- exposes `pub fn router() -> Router<AppState>`;
- registers **full paths** (`"/tickets/{id}"`, not `nest`), so you can find
  the handler for a URL by searching for it;
- keeps handlers private (`async fn`, no `pub`);
- documents each handler with its method and path: `/// GET /tickets/{id} : ...`.

`src/routes/mod.rs` declares every resource module and merges its router.
Keep both lists in alphabetical order.

### Between resources

A resource uses another only through items that resource has made `pub` in
its `mod.rs`: usually a fragment template struct (see
[Composing fragments](#composing-fragments)). Don't reach into another
resource's private items or its files.

### Naming handlers

Name handlers after what they do, using these names where they fit:

| Name      | Method and path          | Returns               |
|-----------|--------------------------|-----------------------|
| `page`    | `GET /` (home only)      | full page             |
| `index`   | `GET /tickets`           | full page             |
| `show`    | `GET /tickets/{id}`      | full page             |
| `create`  | `POST /tickets`          | fragment or redirect  |
| `update`  | `POST /tickets/{id}`     | fragment              |
| `delete`  | `DELETE /tickets/{id}`   | fragment or empty     |
| `events`  | `GET /tickets/events`    | SSE stream            |

Other actions take a verb named after the path segment, as in
`POST /counter/increment` → `increment`.

## Templates

- **All HTML is in askama templates.** Never build HTML with `format!` or
  string concatenation: askama HTML-escapes values and checks templates at
  compile time.
- **Templates sit in their resource's directory**, and are referenced
  relative to `src/routes`: `#[template(path = "tickets/show.html")]`.
- **Name files after what they render**: `page.html` / `index.html` /
  `show.html` for full pages, a noun for fragments (`greeting.html`,
  `ticket_row.html`).
- **Name the struct after the file**: `show.html` → `ShowTemplate`,
  `greeting.html` → `GreetingTemplate`.

### Composing fragments

When a page includes a fragment that a handler also returns on its own, make
the fragment's template struct `pub`, embed it as a field, and render it
with `|safe`:

```rust
#[derive(Template)]
#[template(path = "home/page.html")]
struct PageTemplate {
    greeting: GreetingTemplate, // from crate::routes::counter
}
```

```html
{{ greeting|safe }}
```

`|safe` is only for fields that are template structs, which escape their own
values. Never use it on a plain string.

## htmx

- **Page vs fragment:** a `GET` that a browser navigates to returns a full
  page. A request made by htmx returns only the fragment it replaces, or
  no content when the change arrives over SSE (see
  [Live updates](#live-updates-sse)).
- **Methods:** `GET` must not change state. Use `POST` for changes (or `PUT` /
  `DELETE` where it's clearer).
- **Swap targets:** a fragment's root element carries the `id` that htmx
  targets, and the trigger uses `hx-swap="outerHTML"`, so swapping the same
  fragment in again keeps working.
- **htmx and its extensions** are vendored in `src/routes/assets/` and
  embedded in the binary. Pages load them from `/assets/`. To upgrade one,
  replace the file, update its version comment in `assets/mod.rs`, and give
  the version in the commit message. Don't load scripts from CDNs.

### Live updates (SSE)

When something one user does should show up on other users' pages, push it
with server-sent events through the htmx SSE extension.

- **The stream belongs to its resource**, at `GET /<resource>/events`, with a
  handler named `events`. Name each event after the fragment it carries
  (`greeting`), and send fragments that are complete HTML.
- **Send the current state on connect**, then each change. Pages that
  reconnect after a dropped connection then catch up without a reload.
- **The stream is the only source of updates.** A request that changes shared
  state returns `204 No Content`, and its trigger uses `hx-swap="none"`; the
  page that made the change gets it from the stream like every other page.
  This keeps updates in order: otherwise a slow response could overwrite a
  newer value that already arrived over the stream.
- **Publish changes through state, not from handlers to clients.** Hold the
  value in `AppState` in a `tokio::sync::watch` channel (or `broadcast`, if
  every event matters and not just the latest value); handlers change it,
  and each stream subscribes to it.
- **Never swap the element that holds `sse-connect`**: replacing it closes
  the connection. Put `sse-swap` on it or inside it and swap its contents.
- **Always serve HTTPS, so browsers use HTTP/2.** Over HTTP/1.1, browsers
  allow 6 connections per site, and each open tab holds a stream, so a 7th
  tab would stall. Don't add a plain-HTTP mode. If a proxy terminates TLS in
  front of the app, it must speak HTTP/2 to browsers.

## Handlers and errors

- **Fallible handlers return `Result<T, AppError>`** and use `?`. Add a
  variant to `AppError` for each new kind of failure, mapped to a status code.
- **No `unwrap`, `expect` or `panic!` in request handling.** They're allowed
  at startup in `main.rs` (with a message saying what failed) and in tests.
- **Don't show internal errors to the client.** Log the details, return a
  generic message.
- **Handlers can be cancelled at any `.await`.** When a client disconnects,
  the server drops the handler's future, and code after the current `.await`
  never runs. If a handler makes a change and then has to do something else
  for the change to be complete (such as publishing it to live updates), run
  both steps in `tokio::spawn` and await the task: a spawned task finishes
  even if the handler is dropped. Test it as
  `increment_completes_even_if_the_client_disconnects` does.

## State

- Shared state lives in `AppState` (`src/state.rs`), never in globals or
  `static`s. Every field is cheap to clone (wrap owned data in `Arc`) and has
  a doc comment.
- Handlers take `State<AppState>`, not individual fields.
- Persistent data lives in the database. A value kept in `AppState` as well
  (like the counter, for live updates) is a copy: write to the database
  first, then update the copy.
- The counter is the one exception: `COUNTER_STORE=memory` keeps it in a
  `CounterStore::Memory` instead, for running without a database. Handlers
  use `CounterStore`'s methods, never `db::counter` directly, so they work
  with either store.

## Database

The app uses PostgreSQL through [sqlx](https://docs.rs/sqlx).

### Queries

- **All SQL lives in `src/db/`**, in one module per table, named after the
  table (`src/db/counter.rs` for `counter`). Handlers call these functions
  and never contain SQL.
- **Each query is a function** taking `&PgPool` and returning
  `Result<_, sqlx::Error>`. Name it for what it does (`get`, `increment`,
  `list_by_folder`), not for the SQL it runs.
- **Pass values as bind parameters** (`$1`, `.bind(value)`). Never put values
  into SQL with `format!` or string concatenation.
- **Make each change one statement where you can** (`UPDATE ... RETURNING`),
  so concurrent requests can't interleave between a read and a write. When
  that's not possible, use a transaction.
- Queries are checked at runtime, not compile time, so builds don't need a
  database. Every query function has a test in its module.

### Migrations

Schema changes are SQL files in `migrations/`, applied in order when the app
starts, much as Flyway does. Each applied migration is recorded with a
checksum in `_sqlx_migrations`.

- **Name files `NNNN_description.sql`**: a four-digit number one higher than
  the last, then what it does in snake_case
  (`0002_create_tickets.sql`).
- **Never edit, rename or delete a migration once it's on `main`.** The app
  refuses to start if an applied migration's checksum has changed. To change
  the schema, add a new migration.
- **One logical change per migration**, with a comment at the top saying why.
- Migrations only go forwards: there are no down migrations. To undo one,
  write a new migration that reverses it.

## Tests

- **Every route has at least one test**, in its resource's `tests.rs`.
- **Test through the router**: build the app with `test_support::app(db)` and
  send requests with `test_support::send()`. Assert on the status and the
  HTML returned.
- **Use `#[sqlx::test]` for anything that touches the database.** It gives
  each test its own new database with every migration applied, so tests
  don't share data and can run in parallel.
- Name tests for the behaviour they check:
  `increment_returns_updated_fragment`, not `test_increment`.

## Comments

- Each module starts with a `//!` line naming the paths it serves.
- Comments explain *why*, not *what*. Doc comments (`///`) on every `pub`
  item.
