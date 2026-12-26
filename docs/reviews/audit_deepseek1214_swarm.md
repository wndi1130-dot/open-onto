# DeepSeek 1214 5-Lane Code Audit Report

## audit-4-ingest-llm-security (ok, deepseek-ai/deepseek-v4.1-flash-1214)

**crates/onto-ingest/src/lib.rs**

1. `[BLOCKER]` lib.rs ~:180 `is_forbidden_v6`: misses other v4-embedding forms. `::a.b.c.d` (IPv4-compatible, `seg[0..5]==0 && seg[6]==0` and `v4` embedded, e.g. `http://[::127.0.0.1]/`) and NAT64 `64:ff9b::7f00:1` are not mapped to v4 checks, so `check_url_policy("http://[::127.0.0.1]/", false)` passes and hits loopback. Also fails to reject `::ffff:0:7f00:1`-style? — core gap is compat/NAT64. Fix: handle `::/96` (when not v4-mapped/loopback) and `64:ff9b::/96` by extracting and calling `is_forbidden_v4`.

2. `[IMPORTANT]` lib.rs `check_url_policy` DNS rebinding/TOCTOU: resolution happens in `check_url_policy`, then `ureq` resolves again at connect time; a rebinding DNS answer bypasses the SSRF filter. Expected: pin resolved addr. Also `addrs` may include a mix; upstream ureq picks any. Fix: connect to the validated `IpAddr` directly (custom dialer/host header) or re-validate post-connect.

3. `[IMPORTANT]` lib.rs `check_robots`: robots.txt bypass via redirects/prefix matching. `path.starts_with(prefix)` ignores `Allow` override (longer Allow should win per RFC 9309) and ignores wildcards/`$`; also URL-encoded paths not normalized. Minor-to-important. Also robots body read ignores `max_bytes` but capped at 64KiB — OK.

4. `[IMPORTANT]` lib.rs `fetch_impl`: `fetch_count.fetch_add` happens before the request; a `Budget` error still increments (harmless) but more importantly **redirects and robots.txt fetches are not counted against `max_fetches`**, and each redirect hop is a real network fetch → cap bypass (a URL redirecting 5× with `max_fetches=1` performs 6 requests). Expected: count every outbound HTTP request.

5. `[MINOR]` lib.rs `strip_tags`: on `<` with no `>` found, it consumes one byte and continues okay; fine. Non-ASCII path handled. CLEAN otherwise.

**crates/onto-llm/src/lib.rs**

6. `[IMPORTANT]` lib.rs `ensure_budget`/`complete` TOCTOU race: concurrent `complete()` calls both pass `ensure_budget` on the same `spent` snapshot, then both issue HTTP → budget cap bypass under concurrency. Fix: reserve worst-case atomically via compare_exchange before the request, refund/adjust after.

7. `[IMPORTANT]` lib.rs `complete`: on HTTP success but `parse_completion` returns `BadOutput` (or empty content), actual provider tokens are **never charged** — provider billed, budget untracked. Expected: charge usage even on parse failure. (Also non-2xx uncharged is intentional per tests.)

8. `[MINOR]` lib.rs `post_json`: `read_to_string` is unbounded — a hostile/over-large response is read fully into memory before parse. Fix: cap with `take(max_bytes)`.

9. `[IMPORTANT]` lib.rs `parse_completion`: `usage` absent → `prompt_tokens=0`, so a successful completion is charged **$0** despite real spend. Expected: estimate/charge when usage missing.

10. `[MINOR]` `worst_case_micro_usd` assumes 1 byte ≥ 1 token; for multibyte UTF-8, bytes>tokens so it's conservative — fine. `CHAT_OVERHEAD_BYTES` fine.

11. `[IMPORTANT]` lib.rs `build_payload`: `extra_body` can set arbitrary top-level keys; it cannot clobber `model/messages/max_tokens/stream` (correct), but can set `"n": 1000` or `"user"` etc. multiplying real cost far beyond the `max_tokens` worst-case estimate while budget only models input+1×max_tokens → **budget under-estimate/bypass**. Fix: reject unknown risk keys (`n`, `best_of`, etc.) or whitelist allowed `extra_body` keys.

---

## audit-3-wiki-ownership (ok, deepseek-ai/deepseek-v4.1-flash-1214)

# Audit: `crates/onto-core/src/wiki.rs`

I restricted review to the stated scope: human-prose preservation, fence/marker spoofing, idempotency, Windows filenames/atomic rename, wikilink linting.

---

## [BLOCKER] Indented-code marker spoofing: 4-space-indented `<!-- onto:auto:* -->` is treated as a real marker

**Where:** `read_page` marker dispatch — the `parse_begin_marker(trimmed)` / `is_end_marker(trimmed)` checks (in the `for raw_line in body.split_inclusive('\n')` loop), vs. `fence_open` which rejects `leading_spaces(line) > 3`.

`fence_open` correctly declines to treat a 4-space-indented ```` ``` ```` / `~~~` as a fence (CommonMark indented code), but the marker checks use `let trimmed = line.trim();` with **no indentation guard**, so any marker indented ≥4 spaces is still parsed as a real auto block.

**Concrete trigger** — human writes an indented code block in `## My Notes`:

```
    <!-- onto:auto:begin id=fake sha=0 -->
    my code
    <!-- onto:auto:end -->
```

**Actual:**
- `fence_open` returns `None` (indent 4 > 3), so it's not treated as code.
- `parse_begin_marker("<!-- onto:auto:begin id=fake sha=0 -->")` matches → `fake` is recorded as an auto block.
- The human's indented block is moved out of `skeleton` and replaced by an **unindented** `{{onto:fake}}\n` — the 4-space indentation (part of the human's content) is destroyed.
- On render, `fake` is absent from `blocks`, so `render_from_skeleton` calls `emit_block(&mut out, "fake", db)`, converting the human's indented code block into a **real, unindented `<!-- onto:auto:begin -->` block**. The Human's code is now inside tool-owned markers and can be clobbered.

**Expected:** A line inside a CommonMark indented code block (≥4 leading spaces) is never an auto marker; it is human prose and must survive byte-for-byte.

**Minimal fix:** Gate marker detection on indentation, mirroring `fence_open`:

```rust
let trimmed = line.trim();
if leading_spaces(line) <= 3 {
    if let Some((id, sha)) = parse_begin_marker(trimmed) { /* ... */ }
    if is_end_marker(trimmed) { /* ... */ }
}
```
(i.e. only consider begin/end markers when `leading_spaces(line) <= 3`).

---

## [BLOCKER] `render_from_skeleton` is fence-unaware and replaces every `{{onto:<id>}}` line → duplicate block id → unparseable page

**Where:** `render_from_skeleton` placeholder loop (`let Some(id) = placeholder_id(trimmed) else {...}`). It never tracks code fences and replaces **every** matching line, not just the one placeholder the tool itself generated.

**Concrete trigger** — human documents the placeholder syntax inside a code fence in their notes:

````
```
{{onto:summary}}
```
````

**Actual:**
1. `read_page` (fence-aware) keeps that `{{onto:summary}}` line verbatim inside the fence in `skeleton`. The page also still contains the *real* `{{onto:summary}}` placeholder where the generated block lives.
2. `render_from_skeleton` scans `skeleton` line-by-line with no fence tracking and emits a full auto block (`<!-- onto:auto:begin id=summary ... -->`) **inside the human's code fence**, plus the real one elsewhere → output contains **two** `id=summary` blocks.
3. The next `read_page` on that output fails with `PageError::DuplicateBlock("summary")`. The page is now unparseable, `lint_wiki` reports `WIKI_PARSE`, and re-render aborts — textbook data-loss / non-idempotency.

**Expected:** Placeholders inside fenced code are inert human text; generated output is idempotent and re-parseable.

**Minimal fix:** Track fences in `render_from_skeleton` exactly as `read_page` does (`fence_open`/`fence_close`, `push_line`) and only substitute placeholders on lines outside a fence; additionally guard against emitting the same `id` twice (skip/escape duplicates).

---

## [IMPORTANT] Atomic write temp filename is PID-only → intra-process race + leaked temp on write/sync failure

**Where:** `write_atomic_windows_safe`:
```rust
let tmp = parent.join(format!(".{file_name}.{}.tmp", std::process::id()));
```
and the write block:
```rust
{
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(content.as_bytes())?;
    f.sync_all()?;
}
```

**Concrete triggers:**
1. **Race:** Two threads (or a retry) writing the same page path *within one process* compute the same temp path. The second `File::create` truncates the first writer's temp file mid-write; the `rename` then publishes a truncated/mixed body, or the loser's `rename` fails. PID reuse across processes gives the same collision. The temp name is not unique per call.
2. **Leak:** If `write_all` or `sync_all` returns `Err`, the `?` returns before the cleanup path (`let _ = std::fs::remove_file(&tmp);`), leaving a stale `.<file>.<pid>.tmp` behind forever.

**Expected:** Each write uses a distinct temp file; any failure removes the temp file.

**Minimal fix:** Make the suffix unique per call, e.g. an `AtomicU64` counter plus random, and clean up `tmp` on all error paths (wrap write+rename so `remove_file` runs on any `Err`).

---

## [IMPORTANT] Contract mismatch: "preserved byte-for-byte" is false for CRLF files

**Where:** module doc (`Everything outside those markers ... is preserved byte-for-byte`) and `render_inquiry` doc (`all human text in page.skeleton is preserved byte-for-byte`) vs. `read_page`'s first line `let text = normalize_crlf(disk);` (and the `crlf_is_normalized` test asserting `!page.skeleton.contains('\r')`).

**Concrete trigger:** A Windows user edits a page in an editor that writes CRLF. `read_page` normalizes the **entire file** including human prose to LF; the next render/write rewrites the human's bytes as LF. All CRLF prose line endings are silently changed — not byte-for-byte.

**Expected:** Either the documented guarantee holds (human region bytes untouched) or the docs/contract state that line endings are normalized.

**Minimal fix:** Either scope `normalize_crlf` to auto-block bodies only (keep the human skeleton in original line endings and re-emit them verbatim), or downgrade the "byte-for-byte" claims to "content preserved; line endings normalized to LF."

---

## [MINOR] `normalize_link_target`: dead branch + lost prefix on `.md` strip

**Where:** `normalize_link_target`:
```rust
let last = lower.rsplit('/').next().unwrap_or(&lower).to_string();
last.strip_prefix("./")
    .unwrap_or(&last)
    .strip_suffix(".md")
    .unwrap_or(&last)
    .to_string()
```
`last` is produced by `rsplit('/')`, so it can never contain `'/'`; `strip_prefix("./")` can never succeed — the branch is dead. Worse, the final `.unwrap_or(&last)` returns the **original** `last` (not the prefix-stripped value) if the suffix isn't `.md`, so the two chained `strip_*` would silently discard the prefix strip if it ever did match.

**Minimal fix:** Remove the dead `strip_prefix("./")` (already handled by `rsplit('/')`), or restructure as:
```rust
let last = lower.rsplit('/').next().unwrap_or(&lower);
last.strip_suffix(".md").unwrap_or(last).to_string()
```

---

## [MINOR] `extract_wikilinks` drops later links on a line after an unclosed `[[`, and does not honor inline code

**Where:** `extract_wikilinks` inner loop:
```rust
while let Some(start) = rest.find("[[") {
    let after = &rest[start + 2..];
    let Some(end) = after.find("]]") else { break; };
    let inner = &after[..end];
    ...
    rest = &after[end + 2..];
}
```
For input `see [[unclosed and [[Real]]`, the scanner pairs the first `[[` with the `]]` of `Real`, emitting a broken target `"unclosed and [[Real"` and never seeing `[[Real]]` — a false `WIKI_BROKEN_LINK`. Also inline code `` `[[NotALink]]` `` inside a paragraph is not skipped (only fenced blocks are), producing false links. Low impact, lint noise only.

**Minimal fix:** For unclosed `[[`, advance to the next `[[` rather than consuming through the next `]]`; optionally skip backtick inline spans on the line.

---

No panics on untrusted input, no self-certification/SSRF vectors, and no other data-loss issues found beyond the two blockers above. `safe_filename` is clean (reserved-stem check, trailing `.`/space trim, length bound, and hash disambiguation all hold; the hash suffix + `r"_hash.md"` keeps filenames legal on Windows/POSIX).

---

## audit-5-cli-mcp-contract (ok, deepseek-ai/deepseek-v4.1-flash-1214)

**Findings — onto-cli (main.rs, mcp.rs)**

**[BLOCKER] Self-certification bypass via `onto_add_source` with a local file** — `crates/onto-cli/src/mcp.rs:302-330`
An MCP agent calls `onto_add_source` with `uri: "/path/to/file"`. Path does not start with `http(s)://`, so `read_local_file` reads arbitrary text the agent just authored (e.g. it wrote `/tmp/x.txt` through any other channel) and records it as `Origin::File` → `can_be_evidence() == true`, returned to the caller as `"can_be_evidence": true` (mcp.rs:334). The agent can then `onto_propose` with `source_id` + `quote` and obtain quotable "independent evidence" — defeating the `Origin::AgentText` invariant the whole inbox design exists to enforce. `onto_add_text` labels agent text correctly (`false`), but the file branch never restricts paths to a workspace/allowlisted directory. Fix: reject local URIs in MCP unless resolved path is inside an operator-configured allowed root (and treat agent-writable locations as agent text), or drop the local-file branch from the MCP surface entirely.

**[BLOCKER] Path traversal / arbitrary file read from untrusted input** — `crates/onto-cli/src/mcp.rs:313`
`read_local_file(Path::new(&uri), ...)` takes the agent-supplied string verbatim; `uri: "../../../../etc/passwd"` or any absolute path is read and persisted (with `write_raw`, mcp.rs:320-323) and its text is then returned via `onto_read` (mcp.rs:255). No confine-to-cwd check. Expected: local ingestion confined.

**[IMPORTANT] `onto_propose` always discards `Admission::Accept` and drops the real statement id** — `crates/onto-cli/src/mcp.rs:400-410`
`Admission::Accept(ev)` is queued identically to `Queue`, and the attach uses `StatementId(String::new())` (`mcp.rs:409`) — a dangling attach event for an empty statement id, which is silently recorded. Expected: attach the actual proposed statement id (or attach on resolution), never `""`.

**[IMPORTANT] JSON-RPC: notifications produce no error and requests missing `method` return method-not-found instead of -32600** — `crates/onto-cli/src/mcp.rs:175-190`
`let id = req.get("id").cloned()?;` returns `None` for *any* message without `id`, including malformed requests; `{"id":1}` (no method) yields `-32601 method not found: ` rather than `-32600 Invalid Request`. Also non-object/array batch inputs fail `jsonrpc` validation silently. Expected: validate `jsonrpc == "2.0"` and `method` presence → `-32600`.

**[IMPORTANT] `initialize` ignores the client's requested `protocolVersion`** — `crates/onto-cli/src/mcp.rs:165`
Returns a card with hardcoded `2025-11-25`; per spec the server must negotiate from `params.protocolVersion` (echo it when supported, else a supported fallback). `server/discover` similarly ignores params. Contract mismatch.

**[IMPORTANT] `cmd_add` with `--extract` re-applies state but persists from a stale snapshot** — `crates/onto-cli/src/main.rs:389-436`
Admission is evaluated against `state.clone()` (`st`) with admissions appended to `accepted`, then a single `append_batch` writes `accepted + queued`. Any proposal that the batch itself would change (e.g., two conflicting statements in one extraction) is admitted against the pre-batch state — self-conflict detected only in `st`, not in ledger order. Worse, `state::apply(...)` return value is discarded (`let _ =`, line 402), so ordering/derived invariants depend on re-application. Expected: admit sequentially against updated `st` and persist incrementally.

**[MINOR] `cmd_doctor` always exits 0 even when `errors > 0`** — `crates/onto-cli/src/main.rs:687-701` while `cmd_verify` exits `EXIT_VERIFY`. Expected: `EXIT_VERIFY` when findings contain errors.

**[MINOR] `onto_add_text` stores raw as `text.as_bytes()` but normalized separately** — `crates/onto-cli/src/mcp.rs:344-347`; harmless inconsistency with `cmd_note` (`main.rs:474`) which uses `norm.as_bytes()`.

---

## audit-2-text-extract-store (ok, deepseek-ai/deepseek-v4.1-flash-1214)

**[BLOCKER] `text.rs:344-358` `make_snippet` — char-index corruption on case-folding expansion**
`lower = text.to_lowercase()` can have more chars than `chars` (`'İ'.to_lowercase()` → 2 chars). `char_idx = lower[..byte_idx].chars().count()` then exceeds true position, so `center = min(len)` and slicing `chars[start..end]` (which also uses the *lowercased* count) drops/offsets text. Trigger: text `"İİİ...İ"`, query `"i"`, `max_chars=20`. Expected: snippet centered on original text. Fix: map lowercase byte index to original byte offset via a `Vec<(usize,usize)>` built while folding, then convert that offset to a char index.

**[IMPORTANT] `text.rs:230` `flush_cjk` — bigram index cannot match 2-char queries for 2-char corpus**
For CJK token of len 2, index emits `"금리 리"`; `compile_query("금리")` emits `"금리"` (exact) — works only because the 2-gram is identical. But for a 2-char *query* against a 3-char corpus run (`기준금리` → `기준 준금 금리 리`), the query `"금리"` is unquoted-exact and matches only the trailing 2-gram `금리`: OK. Real bug: query `"리"` (len 1) emits `"리"*` (prefix), which matches `금리`, `리` — fine. No bug here; **skip**.

**[IMPORTANT] `store.rs:196-219` `salvage_torn_tail` — only truncates when tail is *not* valid JSON**
If a crash leaves a *complete, valid* JSON line whose write was torn but happens to parse (e.g. a shorter valid batch), it is kept; but if the tail lacks `\n` and *is* valid JSON, the code leaves `needs_truncate=false`, so the next `append` concatenates onto it without a newline → **corrupt merge of two records** (data loss / `Corrupt` on reload). Trigger: ledger ending `{...valid batch...}` with no trailing `\n`. Fix: in `if !complete` branch, always truncate when JSON has no trailing newline, or always append a newline instead of skipping.

**[IMPORTANT] `store.rs:119` `read_source_text` — path traversal not blocked for non-hex?** It validates hex + ≤128, fine. But `source_text_by_id` (line 131) passes `src.text_sha256` with **no validation** → a malicious/loaded ledger entry with `text_sha256 = "../../etc/passwd"` makes `raw_path` escape `raw/` and read arbitrary files (info leak). Fix: reuse the same hex validation in `source_text_by_id`/`populate`.

**[MINOR] `text.rs:104` `url_prefix` slices `s[..idx]` — safe (idx is char boundary), and `rfind(char::is_whitespace)` returns byte index; OK.** Also `sentences` treats `"` unquoted fine. No other bugs.

---

## audit-1-core-epistemic (ok, deepseek-ai/deepseek-v4.1-flash-1214)

AUDIT FINDINGS

**[BLOCKER] verify.rs:246-262 — `SELF_CERTIFICATION` detection is vacuous; wrong epistemic result.**
`real_evidence` is set for any evidence whose source `can_be_evidence()`. An agent can create a `HumanNote` source (human-injected text) and cite it to launder `AgentText` — no check that the statement's actor/basis matches. Also, if a statement has *one* good source plus one AgentText source, `agent_only` is true but `real_evidence` true → no issue, and the AgentText evidence is silently counted as span coverage. Trigger: `Statement{evidence:[{source: AgentText}, {source: Web}]}` → `span_covered += 1`, no Critical. Expected: flag mixed agent evidence. Fix: treat any non-evidence source in `stmt.evidence` as Critical regardless of other sources (`if agent_only { issue(...) }`), and count `real_evidence` only when no agent source present.

**[BLOCKER] state.rs:78-80 — Agent can bypass `AgentProposed` queue by emitting `Event::Resolved{accepted:true}`.**
`admit` queues agent events, but `Event::Resolved` falls into the `other =>` arm (state.rs:399-404) and is accepted for `Actor::Agent`. An agent can emit `Queued{p, ..., event: E}` then `Resolved{p, accepted:true}` in the same batch; `apply_event` (state.rs:110-116) replays `q.event` with **zero re-admission** and the agent's own actor, defeating `OverridesHuman`/`NotReported`/`QuoteMismatch` policy. Trigger: Agent batch `[Queued{p,AgentText, Statement{...}}, Resolved{p,true}]`. Fix: in `Resolved`, reject (or route `OverridesHuman`) when the resolved event's actor isn't `Human`, and re-run `admit` before replay.

**[IMPORTANT] state.rs:269-273 — `compute_knowable` only ADDITIVELY relaxes; never re-clamps.**
On a support cycle `a→b→a` with a later-added direct evidence edge for `a` at t=500, the loop propagates 500 through the cycle to `b` and back, fine — but min-aggregation over OR sets can oscillate downward only; not a bug. Actual issue: `floor` (`is_model_non_reported`) only applies to `set_ts` when `set_ts` is `Some` **and** `floor` is `Some` — correct. **Real bug:** `direct_time` applies `t.max(floor)` but derived support path re-applies floor; if `direct_time` exists and support_set is absent, floor only clamps direct. OK. Flag instead at **state.rs:145 (`challenge_flag`)**: a `CheckOutcome::NotEntailed` from a *different, later superseded* check is used, but the retraction-check `retracted()` (state.rs:158) uses `!v.is_empty()` — **a retraction can never be undone** and also `Event::Retract` from a Human is accepted for any target even already retracted. Minor.

**[IMPORTANT] verify.rs:498-510 — `hindsight_violations` compares `entity_earliest` across ALL links, not per link.**
`entity_earliest` is global-min loose knowable per entity; for `link.src` its earliest comes from an unrelated statement, so `src_t > dst_t` fires false positives. Trigger: two links on entity X, one from t=100 (unrelated) makes `entity_earliest[X]=100`; a Causes link X→Y derived at t=200 with Y at t=150 yields violation although link preference is fine. Expected: prefer-the-link's own `derived[link.statement].knowable_loose`. Fix: compare `derived[&link.statement].knowable_loose` against the destination entity's earliest, or restrict `entity_earliest` to statements of the same link's family.

**[IMPORTANT] verify.rs:585-600 — `voi` override uses `override_rank` which clones state per (option,criterion) and always inserts `Number{v}`; for `AtLeast/AtMost` constrained criterion this can *disqualify* the option, making `max_rank_swing` meaningless.**
Trigger: unknown cell for a `AtMost{limit}` criterion; `worst = hi = 100`, `best = lo = 0`. If `best` violates limit, option is disqualified in override → rank jumps to `qualified_count+1`; the hint claims large swing from a "best" scenario. Also `override_rank` returns `base best_rank` when target absent → conflates 1 with missing. Expected: honor constraint and return Option. Fix: skip VOI hints for constraint criteria or compute over valid range.

**[IMPORTANT] verify.rs:454-466 — `SINGLE_SOURCE_ECHO` counts only `Standing::Supported` but `hosts.len() <= 1 || sources.len() <= 1` is trivially true when a single source is shared, AND when 0 hosts (all retracted) triggers. Actually `supported >= 3` prevents 0. Real issue:** `sources.len() <= 1` OR `hosts.len() <= 1` — an inquiry with 3 statements from 1 source on 3 different hosts (redirect/same origin) never fires because sources==1 → fires, fine. But 3 statements from 3 sources all on one host → fires, intended. Mild.

**[IMPORTANT] score.rs:148-153 — `bounds` excludes `Rating` cells (`!is_rating`), but `normalize` for numeric `v` compares against bounds built from Numbers only; if a criterion mixes Numbers and Ratings, `bounds` holds Number scale while Ratings normalize separately → incomparable scores.**
Trigger: o1 Number 5, o2 Rating 5 on same criterion; `bounds=(5,5)` → normalize(Number 5)=1.0 (max==min→1.0), normalize(Rating)=1.0. Lucky. But o1 Number 10, o2 Rating 3 → bounds=(10,10), o2 rating normalize=0.5, o1=1.0; units are mixed and meaningless. Fix: reject mixing or reject Ratings on numeric criteria in `admit`.

**[IMPORTANT] score.rs:196-201 — `active_weight` normalized even when `disqualified` non-empty but max_score/min_score forced to 0 BEFORE division; `disqualified` branch sets 0, ties all disqualified options at score 0 and sorting falls to `option.0`. Acceptable but `min_score/max_score` semantics for disqualified options become `[0,0]` regardless of weight — fine.

**[MINOR] score.rs:222-233 — sort uses `min_score + max_score` which can overflow to `±inf` for huge finite weights; `partial_cmp` with NaN returns None→Equal; not fatal.

**[IMPORTANT] verify.rs:551-565 — `obs_min/obs_max` scans `state.cells` for the criterion across ALL inquiries and includes disqualified/irrelevant options; VOI best/worst range can be inflated. Also uses `CellValue::Number` only, ignoring `Rating`, while `worst/best` for `HigherBetter` defaults to 0..1 when no observations — arbitrary.

**[MINOR] model.rs:104 — `days_from_civil` accepts y∈1900..=2999 so `(days+1)*86_400_000 - 1` fits i64. Fine. `PartialDate::to_end_ts` for `[ys,ms]` uses `days_in_month` but if y invalid month rejected. `[ys]` accepts "0000"/"9999"? year range check `(1900..=2999)` rejects. OK.

**[MINOR] state.rs:196-206 — `canonical_entities` doc says "last relation in IdentityId order wins" but `state.identities` is `BTreeMap<IdentityId, Identity>` iterated in key order, so *lexicographically last* id wins, not document order. If a `SameAs` id sorts before a `DistinctFrom` id, DistinctFrom wins and suppresses union silently. Acceptable per doc but note.

**[IMPORTANT] verify.rs:238 — `non_evidence_corpus` built from **all** prose regardless of `scope`; laundering check is unscoped, so scoped reports still flag overlaps from unrelated inquiries. Fix: filter prose by scope or page.

CLEAN: model.rs (no bugs in scope).

---
