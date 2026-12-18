# Wontopos — long-term memory for AI agents

```toml
[dependencies]
wontopos = "2"
tokio = { version = "1", features = ["full"] }   # the examples below are async
serde_json = "1"                                 # metadata is passed as JSON
```

Get an API key in the [console](https://wontopos.com). Keys look like `wos-live-...`;
`Client::from_env()` reads `WONTOPOS_API_KEY` from the environment instead.

```rust
use wontopos::{Client, WosError};

#[tokio::main]
async fn main() -> Result<(), WosError> {
    let mem = Client::new("wos-live-...");

    // Each end-user / agent / topic gets its own store — create it once.
    // (A "default" store already exists, so you can skip this and omit the id.)
    mem.create_store("alice").await?;
    mem.add("she prefers tea over coffee", "alice", serde_json::json!({})).await?;

    // one call → short-term + long-term + context, ready for your LLM prompt
    let ctx = mem.recall("what does alice drink?", "alice").await?;
    println!("{:?}", ctx);
    Ok(())
}
```

## Why

- **The same in every language** — identical recall whichever language a memory was written in (Korean · Japanese · Chinese · English).
- **We never run an LLM over your stored memories.** Sleep, when you turn it on, runs on your own model with your own key.
- **Bounded retrieval** — `recall()` returns the recent turns (on Scroll 2: 50 lines by default, and `short_term_limit` sets 0 to 100), at most `limit` long-term memories (default 10, up to 20) and at most `context_limit` rows of the surrounding conversation (default 10, up to 20), however much you've stored. Your LLM bill stops growing with history.

## Methods

| Method | What it does |
|---|---|
| **Write** | |
| `add(content, user_id, metadata)` · `add_with` · `add_opts` | Store one memory. Alias `store`. `add_with` takes an `image`, and `add_opts` takes `created_at`, when it was said (from Scroll 2 on). |
| `add_turn(user_msg, assistant_msg, user_id)` | Store one exchange of a conversation. |
| `add_bulk(content, user_id, category)` · `add_bulk_with` | Backfill a long history in one call. |
| `update(old_memory_id, new_content, user_id)` | Replace a fact that changed. The old version stays in its history. |
| `*_idempotent` | The same writes with an idempotency key of your own. |
| **Read** | |
| `recall(query, user_id)` · `recall_opts` · `recall_with` | The recent turns, the memories that match and the conversation around the best one, in one call. On Scroll 2, the last three days by part of the day too. |
| `search(query, user_id, limit)` · `search_opts` · `search_with` | The memories that match, best first. `limit` caps these, and each `verify` pass adds up to `limit` more; the assistant's own words and image memories, when there are any, follow them (with `filters`, the assistant's words are left out). For an LLM's context, use `recall`. |
| `search_full` · `search_full_with` | The same search with each part kept apart, `images` and `verify_used` included. |
| `search_self` · `search_self_with` | The assistant's own words, kept apart from what others said. |
| `history(user_id)` | The recent conversation. |
| `memory_tools_preset(user_id, None, "S-2")?.with_seen(true)` | Adds `memory_recent` and `memory_seen` to the memory tools: the recent conversation, newest first, and the memories held for one of its lines as they stand now. Off by default; `memory_recent` takes each reply's count from `history`, and `memory_seen` asks `seen` once. `with_recent_turns(n)?` sets how many lines `memory_recent` shows, 0 to 100 (default 50). |
| `get(user_id, memory_id)` | One memory by id and its metadata. |
| `list_memories` · `export_memories` | Every memory in a store, a page at a time or all at once. |
| `lineage(user_id, memory_id)` | The edits that followed one memory. |
| `revisions(user_id)` | How many of a store's memories were edited. |
| `stats(user_id)` | Counts for a store. |
| `engram` · `engram_with` · `list_engrams()` | Built-in retrieval routines, and the ones a model can run. |
| **Photos** | |
| `list_images` · `export_images` | A store's image memories, newest first: a page at a time, or all at once. For a large store, walk `list_images` with its cursors. |
| `get_image(user_id, memory_id)` | The bytes of one image, and its content type. |
| `forget_image(user_id, memory_id, preview)` | Remove the photo from a memory. `preview` first says whether the memory itself stays. |
| **People** | |
| `add_speaker` · `list_speakers` · `remove_speaker` | Register, list and unregister the people a store hears from. |
| `by_speaker(speaker, user_id, ...)` | What one person said, newest first. |
| **Stores** | |
| `settings(user_id)` · `set_settings(user_id, &SettingsOpts)` | A store's time zone and default speakers, and setting them. A Scroll 2 store needs both before its first write. |
| `create_store` · `list_stores` · `delete_store` | One isolated memory space per end-user, agent or topic. Where only an admin key lists stores, `list_stores` with a standard key gets a 403 (`ErrorKind::PermissionDenied`). |
| `delete(user_id, memory_id)` · `delete_all(user_id)` | Delete one memory, or every memory in a store. `delete_all` also clears the store's time zone and speakers, so a Scroll 2 store needs `set_settings` and its speakers again before the next write. |
| **Account** | |
| `list_models()` | The models you can use, and what each can do. |
| `usage(days)` | What this key, its workspace and its stores have spent. Free. |
| `ping()` | Check the key and the connection. |
| `key_scope()` | What the key may do: `"full"`, `"read"` or `"admin"`. An admin key lists stores and reads usage, and opens no memory. |
| **Client** | |
| `with_model` · `with_user` · `with_deadline` · `with_timeout` · `with_retries` | A copy of the client with another model, store, budget, timeout or retry count. |
| `Client::from_env()` · `with_base_url` · `rate_limit()` | A client with the key from the environment, or another API host; the last call's rate-limit numbers. |

Every method that works on a store takes a `user_id` — it names the **store**: one isolated memory space per end-user, agent, or topic, then per workspace. WHO said each memory inside a store is the `speaker` tag below — storing the assistant's own words never needs a separate id.

## Memory tools presets

The memory tools have two presets on scroll-2:

| Preset | For | Its first look |
| --- | --- | --- |
| `S-2` | measuring memory | the question alone, the assistant's own lines included |
| `S-2-live` (default) | everyday conversation | the question with the last two lines said in the past five minutes, the assistant's own lines left out, spread across topics and time |

## Putting recall into a prompt

```rust
let ctx = mem.recall(&user_message, "alice").await?;

let mut system = String::from("What you remember about this user, most relevant first:\n");
for m in ctx.memories() {
    system += &format!("- {}\n", m.content);
}
system += "\nFrom the last three days:\n";
for m in ctx.room_memories() {
    system += &format!("- {}\n", m.content);
}
system += "\nAround the most relevant memory:\n";
for row in ctx.context_rows() {
    system += &format!("{row}\n");
}
system += "\nThe conversation so far:\n";
for t in ctx.turns() {
    system += &format!("{}: {}\n", t.role, t.content);
}

// Call your language model with `system` and the user's message, then store the exchange:
mem.add_turn(&user_message, &reply, "alice").await?;
```

Each row of `context_rows()` starts with `[before] `, `[match] ` or `[after] `: where it
sits next to the best memory. Keep every list in the order it arrives. On Scroll 2 the rooms' memories, from the last three days, come in
`room_memories()`. Rooms are Scroll 2's: another model has none, and a client on another model refuses a call that names one before
it is sent.

## Who said it (speakers)

Every memory can carry a speaker: `"me"` for the assistant's own words, or a
person's name. Speakers are explicit, like stores: register a person once,
then store under their name — a typo can never silently become a new person.
`search_with` accepts a speaker too, to recall one person only.

```rust
mem.add_speaker("Bob", "alice").await?;      // once per person
mem.add("I promised to send the report on Friday", "alice", serde_json::json!({"speaker": "me"})).await?;
mem.add("Bob said the deadline moved to Tuesday", "alice", serde_json::json!({"speaker": "Bob"})).await?;
mem.search_with("what did Bob say about deadlines?", "alice", 10, serde_json::json!({"speaker": "Bob"})).await?;
```

Memories arrive best-first, and the assistant's own words and image memories, when there
are any, follow them in their own order. Take the slice in the order given. `similarity` is a raw
closeness score, not the ranking key: what produces the order is internal and is not
returned, so sorting by it makes results worse. There is no `score` field.

`list_speakers` shows the registered people with per-person memory counts;
`remove_speaker` unregisters (memories stay; on Scroll 2 and `tablet-2` they keep the name too; a store's default speaker cannot be removed, 409 `speaker_is_default`). A store registers
up to 50 people to start (a limit we plan to raise); `"me"` never needs
registration and never counts against it.

## Starting a store on Scroll 2

A Scroll 2 store keeps the real time of every memory and who said it, so it needs its
time zone and its speakers before the first write. A write before that is refused with
`time_zone_required` or `speaker_required`, and nothing is stored.

```rust
use wontopos::{Client, DefaultSpeakers, SettingsOpts};

let mem = Client::new("wos-live-...").with_model("scroll-2");
mem.create_store("alice").await?;
mem.add_speaker("Alice", "alice").await?;   // the person
mem.add_speaker("Mina", "alice").await?;    // the name your assistant goes by
mem.set_settings("alice", &SettingsOpts {
    time_zone: Some("Asia/Seoul".into()),
    default_speakers: Some(DefaultSpeakers {
        user: Some(Some("Alice".into())),
        assistant: Some(Some("Mina".into())),
    }),
    ..Default::default()
}).await?;

mem.add_turn("I moved to Busan last week.", "Noted. How is the new place?", "alice").await?;
let ctx = mem.recall("where does alice live?", "alice").await?;
```

## Photos

On a model whose `list_models()` capabilities include `images`, a memory can carry a photo.
The caption is still required.

```rust
use base64::Engine as _; // the base64 crate

let data = base64::engine::general_purpose::STANDARD.encode(std::fs::read("beach.jpg").expect("read"));
let stored = mem
    .add_with("At the beach with Bob", "alice", serde_json::json!({}),
              serde_json::json!({"image": {"data": data, "taken_at": "2026-08-14"}}))
    .await?;

let (bytes, content_type) = mem.get_image("alice", stored["id"].as_str().unwrap_or_default()).await?;
```

Both edges must be 700px or more, the long edge at most 2500px and the file at most 7MB;
anything else is refused (400) with the reason. A long edge over 1568px is stored at
1568px, so keep your own copy of the original. `search` returns image memories after
the others, and `list_images` pages through them newest first. `forget_image` removes the
photo, and it can remove the whole memory with it: call it with `preview` set first, and
`memory_kept` says whether the memory stays.

## Export, edit history and usage

- **Export:** `export_memories(user_id)` returns every memory in a store, the text you
  stored and its metadata; `export_images(user_id, None)` every image memory.
- **Edit history:** `update` replaces a fact that changed. `lineage(user_id, memory_id)`
  lists the versions from the id you pass forward, oldest first, and marks the one in force
  with `is_current`; pass the first version's id to see the whole history.
  `revisions(user_id)` counts how many of a store's memories were edited.
- **Usage:** `usage(days)` reports this key's spend, the workspace's spend over the window,
  the stores that spent the most, and the balance. It is free, and works at a zero balance.
  Where only an admin key sees the stores, `stores` is empty and `stores_admin_only` is true.

## Asking again and wider passages

`verify` (0-3) asks the same question again past the memories already returned, and
each pass adds up to `limit` more. The passes stop early only when one finds nothing
new or fails, so on a store with more matches than that every pass runs: raise it when
the first answer falls short, not on every search. `search_full` reports the passes in `verify_used`.

`expand: Some(true)` widens each match to the passage of its conversation, and `Some(false)` keeps single memories. Left out, the model decides: Scroll 2
widens and Tablet 2 does not. A `speaker` filter turns it off.

```rust
use wontopos::SearchOpts;

let opts = SearchOpts { verify: Some(1), expand: Some(true), ..Default::default() };
let hits = mem.search_opts("when did alice move?", "alice", 10, &opts).await?;
```

## Recall caching

Opt in per search and a repeated query reuses the previous result at 10% of the
normal rate; an extended one reuses part of it (Tablet and Scroll models).

It is not free to turn on: the FIRST call writes the cache and bills the query
tokens at 2x for a `5m` TTL, 3x for `1h`. The same query again inside the TTL bills
its query and its results at 0.1x. A query that extends the cached one (its text plus
more) bills the cached part at 0.1x, the new part at the write rate and its results
at the normal rate. A store keeps one cached query per model and set of options, so a
different query replaces it. So it pays for a query you repeat or extend, and costs
more for one you issue once — do not switch it on globally. Any write to the store invalidates its cache
at once, so a hit can never predate a new memory.

```rust
let hits = mem.search_with("...the conversation so far...", "alice", 10,
                           serde_json::json!({"cache_control": {"ttl": "5m"}})).await?;  // or "1h"
```

## When each call's time shows

Keep one client for the life of your process: it reuses its connection while one is open,
and a new connection costs extra round trips to the service. A connection left idle for 90
seconds is closed, and a copy made by `with_timeout` opens its own, so set the timeout once
and keep that copy. A `ping()` shortly before a call whose time shows opens the connection
ahead of it. `ping()` is a metered call itself, so make it where the wait would show, not
before every call. In a voice app, start `recall` while the speech is still being
transcribed.

## Reliability

Built in, no configuration needed:

- **Automatic retries** — 429 and a 409 for a write already in flight always, and 408 /
  502 / 503 / 504 or a connection error only when a retry cannot double-process a write.
  The calls that are safe to send again retry all four: the reads sent as POST (`search`,
  `recall`, `get`, `list_memories`, `stats`, ...), the GET and DELETE calls (`ping`,
  `list_stores`, `list_speakers`, `list_models`, `list_engrams`, `usage`, `delete_store`,
  `remove_speaker`, `forget_image`), and the memory writes (`add`, `add_turn`, `add_bulk`,
  `update` and their variants) and the sleep's writes (`sleep_done`, `write_sleep_files`,
  `write_sleep_notes`). Those carry an idempotency key, so the service answers a
  repeat with the first attempt's result instead of storing again. The other writes sent
  as POST (`create_store`, `add_speaker`, `delete`, `delete_all`) get 429, that 409 and
  connect-level failures only. Twice, with exponential backoff + jitter, honoring the
  server's `Retry-After` up to 30s. Tune with `client.with_retries(n)`; `0` disables.
  A write sent again after a 408, 502, 503 or 504 or a connection error can end in a 409 for
  its key, as under Your own retries: `e.outcome()` says what became of the first attempt,
  and `"stored"` means it was stored, so do not send it again.
- **Your own retries** — the `*_idempotent` methods take a key of yours, for a retry that
  is yours (a job that is re-run, a queue that redelivers). The service keeps a key for 24
  hours and answers a repeat with the first response, marked `"replayed": true`. When the
  first attempt did not come back with an answer, so whether it was applied is not known,
  a repeat is refused with a 409 rather than stored twice: check before sending
  it again under a new key. The error's `outcome()` says which case it is: `"unknown"` is
  this one, and `"stored"` means the first attempt was stored and only its answer was not
  kept, so do not send it again. Derive the key from what you store
  (`format!("import:{}", row.id)`), never a constant.
- **Redirects refused** — the API key never follows a 3xx to another host.
- **Timeouts** — 30s per attempt and 10s connect by default, and 200s for `add`,
  `add_turn`, `add_bulk` and their variants: storing a long text can take the service
  up to three minutes. A `client.with_timeout(secs)` you set applies to every call. A total budget
  for the whole call across every retry is `client.with_deadline(Duration)`. At the
  defaults one call can hold for three attempts and the backoff between them, which a
  handler with five seconds cannot use.
- **Key never in logs** — `{:?}` on a `Client` masks the API key.
- **Wipe guard** — `delete` with an empty `memory_id` errors instead of silently
  meaning "delete everything"; wiping a store is only ever the explicit
  `delete_all` / `delete_store`.

## Security

Built in, none of it configurable off:

- **TLS 1.2 floor** and certificate verification that cannot be disabled.
- **Redirects refused** — a 3xx is an error, so the key never follows one to
  another host.
- **Response size cap** — anything over 64MB is refused instead of buffered.
- **Key hygiene** — keys are trimmed (a stray newline from a file otherwise
  becomes a mystery 401); model names are validated before they reach a header.
- **`Client::from_env()`** reads `WONTOPOS_API_KEY` (or `WOS_API_KEY`) — keep
  keys out of source code.
- Plain-HTTP base URLs on non-local hosts warn.

## Errors

Any non-2xx response is `WosError::Api { status, message }`.
`e.code()` is the service's own name for the failure when it sent one, such
as `self_version_conflict` or `sleep_expired`. `e.conflicts_with()` is the existing
store id a `409` says this store's id collides with; retrying cannot fix that one, and
it is `None` on every other error. On a `409` for a repeated idempotency key,
`e.outcome()` is what became of the first attempt (see Reliability). When the server sent a request id, `message` carries
`(request_id: ...)` — include it when contacting support.

On a `402`, `e.reason()` is why: `tier_cap_reached` (the month's spend cap for the
account's tier), or on a key in a subscription's workspace `weekly_limit_reached`,
`weekly_limit_insufficient` or `subscription_inactive`; `e.resets_at()` is when the
subscription week resets, on a 402 that said this week is used up.

These values ride at the very end of `message`, as ` [code: <code>]`,
` [conflicts_with: <store id>]`, ` [reason: <reason>]`, ` [resets_at: <time>]` and then
` [outcome: <outcome>]`,
each only when the answer carried it; the accessors read them from there, and `Display`
(`{e}`) leaves them out.

```rust
match mem.search("...", "alice", 10).await {
    Ok(memories) => { /* ... */ }
    Err(WosError::Api { status: 401, .. }) => eprintln!("API key invalid or revoked"),
    Err(WosError::Api { status: 429, .. }) => eprintln!("Rate limited"),  // already retried twice by then
    Err(e @ WosError::Api { .. }) => eprintln!("{e}"),
    Err(WosError::Network(e)) => eprintln!("network: {e}"),
}
```

A retired model answers `410`, and `e.is_gone()` is true: retrying cannot succeed, so
name a live model (`list_models()` lists them, with `retires_at` on one that is
scheduled to retire). Before the day, the client prints a warning once with the date the
model you use retires. `delete_store` still works under a retired model. A `410` whose
code is `sleep_expired` is a sleep plan too old to finish, not a retired model:
`is_gone()` is false for it, and it keeps the service's own message. Read again and run
the sleep anew.

## A different API host

Point the client somewhere other than the default endpoint - a dedicated region,
a proxy of your own, or a local test server:

```rust
let mem = Client::with_base_url("wos-live-...", "https://api.example.com");
```

## Links

- Homepage: <https://wontopos.com>
- API reference: <https://wontopos.com/en/why> (Developers tab)

## Reporting a bug

Found something wrong, or something that looks unsafe? Tell us — every report gets read.

- Bugs: <https://wontopos.com/contact?topic=bug>
- Security: <https://wontopos.com/contact?topic=security> (also published at
  [`/.well-known/security.txt`](https://wontopos.com/.well-known/security.txt))

Include the SDK version (the one in Cargo.toml) and the language. If it involves a store id or a
memory, describe the shape rather than pasting the contents — we do not need your
data to fix it.

## Changelog

The three clients release in lockstep — same version, same surface, same day. Patch
releases are additive. Nineteen inside 2.2 were not, deliberately and each with its
reason; the changelog lists them.

See [CHANGELOG.md](https://github.com/wontopos/wontopos-rust/blob/main/CHANGELOG.md).
