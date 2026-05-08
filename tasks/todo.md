# Current Task: README And Initial Git Commit

## Objective

Add a high-quality project README and create an initial git commit suitable for `git@github.com:RobinLinus/bitcoin-roulette.git`.

## Plan

- [x] Inspect the workspace, protocol notes, tests, and server entry points.
- [x] Write `README.md` with project overview, safety status, architecture, setup, run, test, protocol notes, and roadmap.
- [x] Make small metadata hygiene updates only if directly relevant to the README/repository.
- [x] Verify formatting/build/tests enough to prove the README instructions and code state are credible.
- [x] Review git diff and avoid committing local runtime artifacts such as `.bitcoin-signet/`.
- [x] Stage the intended files, create the initial commit, and configure the GitHub SSH remote if needed.
- [x] Document results in this task section.

## Review

- Added `README.md` with project overview, safety warnings, workspace layout, quick start, tests, API notes, runtime modes, protocol summary, and roadmap links.
- Updated workspace repository metadata to `https://github.com/RobinLinus/bitcoin-roulette`.
- Ignored `.bitcoin-signet/` so local Bitcoin Core runtime data is not committed.
- Fixed two small `roulette-core` clippy findings discovered during verification.
- Verified with `cargo fmt --check`, `cargo test`, and `cargo clippy --workspace --all-targets -- -D warnings`.
- Created the initial commit and configured `origin` as `git@github.com:RobinLinus/bitcoin-roulette.git`.

# Webapp Implementation Plan: Roulette Payment Channel

## Objective

Implement the roulette payment-channel protocol as a webapp with a Rust server and a Rust-first shared codebase. The initial target is a safe regtest/simulation product, not mainnet custody. The architecture should maximize reuse between server and client while keeping consensus-critical transaction and script logic testable outside the web UI.

## Primary User Story

As a player, I open the casino webapp in my browser, jointly fund a regtest 2-of-2 payment channel with the casino server, place roulette bets, verify the stake/liability/bond math locally before signing, play fast off-chain rounds against the server, and retain enough signed enforcement data to unilaterally resolve the latest channel state on-chain if the casino misbehaves.

## Product Scope

- Build a two-party roulette channel demo where the Rust server is the casino and the browser is the player.
- Jointly fund the channel: the player and casino both contribute inputs to a shared 2-of-2 funding output.
- Track separate player and casino channel balances from the initial funding transaction onward.
- Support arbitrary roulette betting patterns compiled into a 37-result gross payout table.
- Support off-chain cooperative rounds with explicit commitment, reveal, settlement, and revocation states.
- Support unilateral dispute modeling on regtest, including transaction/script generation, timeout paths, and revoked-state punishment flows.
- Use Rust for the server, protocol engine, Bitcoin transaction/script tooling, and preferably the browser client through WASM.
- Do not support real-value mainnet play until regtest adversarial tests, fee-bump modeling, and external review are complete.

## Production Readiness Roadmap

This section is the source of truth for priority. The older milestone sections below remain useful context, but production work should be pulled from this roadmap in order. Do not promote signet broadcast, mainnet, deposits, withdrawals, or real-money play until every P0/P1/P2 gate is complete and reviewed.

### Production Definition

- [ ] Production means a player can fund, play, settle, recover, and dispute without trusting the casino UI or server state.
- [ ] Production means every balance-changing state has durable storage, signed transaction inventory, replay protection, and recovery instructions.
- [ ] Production means every on-chain path has been broadcast and verified on regtest, then signet, before any real-value environment.
- [ ] Production means legal/compliance approval exists for each launch jurisdiction; technical readiness is not launch permission.
- [ ] Production means a third-party Bitcoin/protocol security review and a webapp/security review have completed with fixes tracked.

### P0: Stop Shipping Demo Assumptions

- [ ] Remove all fixed demo keys, txids, funding inputs, hard-coded shares, and fake funding outpoints from production paths.
- [x] Split `demo`, `regtest`, `signet`, and future `mainnet` modes at the type/config level so demo code cannot be enabled accidentally.
- [x] Add explicit feature gates:
  - demo simulation;
  - regtest broadcast;
  - signet broadcast;
  - real-value mode.
- [ ] Make broadcast impossible unless the mode, wallet, network, chain, and operator confirmation all match.
- [ ] Replace string-built JSON with typed request/response structs, `serde`, protocol versions, and schema tests.
- [ ] Move stable API DTOs into shared crates so server, client, and tests use one protocol boundary.
- [x] Add idempotency keys and replay protection for every state-changing request.
- [ ] Add property tests for payout-class partitioning, balance conservation, roll derivation, invalid preimages, and state transitions.
- [ ] Add repeated-round randomness tests proving both player and casino commitments change and outcomes vary.
- [ ] Write a machine-checkable protocol spec covering funding, round setup, signature exchange, reveal, revocation, close, dispute, and recovery.

### P1: Real Bitcoin Engine Before Any Broadcast UX

- [ ] Choose current Rust Bitcoin dependencies from primary docs and pin versions:
  - `bitcoin`;
  - `secp256k1`;
  - PSBT/wallet/RPC stack;
  - Miniscript only if it does not obscure required custom Tapscript behavior.
- [ ] Replace `roulette-bitcoin` templates with concrete Bitcoin transaction/script types.
- [ ] Generate real Taproot trees, script leaves, control blocks, witnesses, sighashes, and deterministic test vectors.
- [ ] Implement interactive joint-funding PSBTs with real player and casino inputs.
- [ ] Implement signature exchange for:
  - funding transaction;
  - both commitment transactions;
  - reveal transactions;
  - all settlement class transactions;
  - no-reveal timeouts;
  - revocation/punishment spends;
  - anchor/CPFP fee bump transactions.
- [ ] Enforce the rule: no party revokes an old state until it has every signature needed to enforce the new state.
- [ ] Add script simulation tests for every leaf and witness order:
  - matching settlement class succeeds;
  - wrong payout class fails;
  - wrong preimage length fails;
  - wrong commitment fails;
  - malformed witness fails;
  - CSV paths fail before maturity and pass after maturity.
- [ ] Add fee and dust policy:
  - dust checks for every output;
  - package/anchor strategy;
  - fee reserve accounting;
  - fee spike recovery tests;
  - mempool pinning analysis.
- [ ] Build a regtest harness that starts isolated Bitcoin Core, funds wallets, mines blocks, broadcasts transactions, and asserts final wallet balances.
- [ ] Broadcast every required path on regtest:
  - joint funding;
  - cooperative close;
  - player-started unilateral reveal/settle;
  - casino-started unilateral reveal/settle;
  - player no-reveal timeout;
  - casino no-reveal timeout;
  - revoked-state punishment;
  - same-block/rapid-descendant stale-state attempt;
  - CPFP/anchor recovery.

### P2: State, Keys, Recovery, And Watchtower Safety

- [ ] Design production storage before adding more protocol branches:
  - channel state snapshots;
  - latest signed state;
  - unsigned/signed transaction inventory;
  - revocation secrets;
  - preimages and commitments;
  - wallet descriptors;
  - audit log;
  - idempotency records.
- [ ] Use an embedded DB for local/dev and a production DB plan with migrations, backups, restore drills, and corruption tests.
- [ ] Encrypt secrets at rest and define key rotation procedures.
- [ ] Move casino signing into an isolated signer boundary:
  - dev signer;
  - production signer abstraction;
  - HSM/hardware/remote signer option;
  - no raw private keys in request handlers.
- [ ] Decide player signing model:
  - browser demo key only for test modes;
  - external wallet/signer path for real funds;
  - clear UX explaining what the browser can and cannot sign.
- [ ] Add crash-recovery tests at every phase:
  - before funding broadcast;
  - after funding broadcast;
  - after commitment exchange;
  - after player reveal;
  - after casino reveal;
  - during dispute;
  - during CSV countdown.
- [ ] Add watchtower/monitoring plan so a player can recover if the browser is closed or the casino disappears.
- [ ] Add export/import of emergency recovery bundles for the player.

### P3: Production Server And API Platform

- [ ] Move from hand-rolled `TcpListener` HTTP to `axum`/`tokio` with structured routing, middleware, and graceful shutdown.
- [ ] Implement WebSockets or server-sent events for live state:
  - funding confirmations;
  - round phases;
  - signature readiness;
  - reveals;
  - balance updates;
  - dispute broadcasts;
  - CSV countdowns.
- [ ] Add authentication/session model appropriate to the deployment mode.
- [ ] Add rate limits, request size limits, CSRF/CORS policy, security headers, and structured error responses.
- [ ] Add observability:
  - structured logs with no secret leakage;
  - metrics;
  - tracing spans per channel/round;
  - health/readiness endpoints;
  - alerting on stuck rounds and expiring CSV windows.
- [ ] Add configuration management:
  - typed config;
  - secret loading;
  - per-network node/wallet settings;
  - safe defaults;
  - startup validation that refuses impossible or dangerous settings.
- [ ] Add CI checks:
  - format;
  - clippy;
  - unit tests;
  - property tests;
  - regtest integration tests;
  - browser tests;
  - dependency audit;
  - secret scan.
- [ ] Add release process:
  - reproducible builds;
  - tagged versions;
  - migration plan;
  - rollback plan;
  - changelog;
  - deployment smoke tests.

### P4: Player UX That Is Safe Under Stress

- [ ] Product principle: default UX must look and feel like a regular online roulette table; payment-channel/protocol details are infrastructure and should be hidden unless the player opens trust, fairness, history, or recovery views.
- [ ] Define the first-viewport casino table layout:
  - full-width roulette felt/table as the dominant surface;
  - chip rack fixed near the table;
  - balance, total bet, last win/loss, and recent rolls visible at a glance;
  - one primary `Play` action;
  - no visible commitments, preimages, tx templates, funding keys, payout-class internals, or JSON-like labels in the default view.
- [ ] Add normal casino information architecture:
  - top bar with balance, cashier, help, settings, and responsible-gaming access;
  - left/center game table;
  - right rail for bet slip, result history, and round status;
  - bottom/mobile drawer for chips and bet controls;
  - modal/drawer surfaces for cashier, fairness proof, history, and recovery.
- [ ] Replace protocol wording in player-facing copy:
  - `Propose round` -> hidden advanced action;
  - `Player commit` -> hidden advanced action;
  - `Casino reveal` -> hidden advanced action;
  - `Settlement proof` -> `Fairness proof`;
  - `Dispute inspector` -> `Recovery / dispute tools`;
  - `Signet status` -> `Testnet connection` in non-production modes only;
  - `Channel balance` -> `Playable balance` plus optional technical detail.
- [ ] Add a game-flow state machine for UX:
  - `Place bets`;
  - `Ready to play`;
  - `Bets closed`;
  - `Spinning`;
  - `Result`;
  - `Paid`;
  - `Needs attention`;
  - `Recovery available`.
- [ ] Add roulette wheel animation/result presentation:
  - wheel or result strip animation starts after `Play`;
  - roll reveal feels like a casino result, not a protocol response;
  - winning number and table cells highlight;
  - winning chips pulse/highlight;
  - loss state is clear but calm.
- [ ] Add complete betting ergonomics:
  - chip denominations with active chip state;
  - undo;
  - clear;
  - repeat;
  - double;
  - remove-chip mode for touch devices;
  - max-bet affordance constrained by solvency;
  - disabled states that explain why an action is unavailable.
- [ ] Add complete roulette hit zones:
  - straight;
  - split;
  - street;
  - corner;
  - line;
  - columns;
  - dozens;
  - red/black;
  - odd/even;
  - low/high;
  - neighbor/announced bets only if intentionally supported later.
- [ ] Add bet slip that reads like a casino bet slip:
  - bet label;
  - chip stack;
  - stake;
  - possible win;
  - total stake;
  - max possible payout;
  - remove row affordance.
- [ ] Add cashier UX that abstracts channel funding:
  - `Add test funds` in demo/regtest;
  - `Deposit`/`Withdraw` only after legal and production gates;
  - funding/confirmation progress shown as simple steps;
  - advanced channel details behind an expandable technical receipt.
- [ ] Add fairness UX without protocol clutter:
  - concise `Provably fair` drawer after each round;
  - show player seed/share, casino seed/share, formula, and result only when requested;
  - plain-language explanation first;
  - raw commitments and proof export in advanced section.
- [ ] Add recovery/dispute UX without scaring normal players:
  - default hidden unless something is wrong;
  - status banner if casino is offline, reveal withheld, or CSV deadline approaches;
  - `Protect my funds` primary recovery action;
  - technical transaction graph only in advanced recovery view.
- [ ] Upgrade the UI from prototype to production flow:
  - first viewport is roulette table, chips, balances, and result history;
  - protocol/debug panels are secondary;
  - mobile and desktop layouts are verified by screenshots.
- [ ] Finish complete roulette betting:
  - straight;
  - split;
  - street;
  - corner;
  - line;
  - columns;
  - dozens;
  - red/black;
  - odd/even;
  - low/high.
- [ ] Add local client verification:
  - verify server payout table from submitted bets;
  - verify casino commitment before player commitment;
  - verify settlement proof after reveal;
  - verify balances and payout class;
  - reject mismatched server data.
- [ ] Add user-facing state and failure handling:
  - insufficient balance;
  - casino offline;
  - player secret missing;
  - funding pending;
  - dispute needed;
  - CSV deadline approaching;
  - recovery bundle missing.
- [ ] Add result history and fairness proof view that normal players can understand without reading raw protocol logs.
- [ ] Add accessibility checks and keyboard/touch support for all betting controls.
- [ ] Add browser tests for winning, losing, reload, repeated rounds, mobile layout, and dispute prompts.
- [ ] Add UX acceptance screenshots:
  - desktop normal play;
  - desktop result/win;
  - desktop result/loss;
  - mobile normal play;
  - cashier/funding flow;
  - fairness proof drawer;
  - recovery warning;
  - advanced technical details hidden by default.
- [ ] Add user-test checklist:
  - a player can place a bet without understanding channels;
  - a player can understand a win/loss result in under five seconds;
  - a player can find fairness proof if curious;
  - a player can recover/protect funds when warned;
  - no protocol jargon appears in the default game flow.

### P5: Compliance, Legal, And Responsible Gaming Gate

- [ ] Retain counsel for gambling, money transmission/custody, sanctions, tax, privacy, and consumer-protection analysis in intended jurisdictions.
- [ ] Define launch jurisdictions, blocked jurisdictions, and geofencing requirements with counsel.
- [ ] Define KYC/AML/sanctions requirements before any real-money deposits or withdrawals.
- [ ] Add age/eligibility controls required by launch jurisdictions.
- [ ] Add responsible-gaming controls:
  - deposit limits;
  - loss limits;
  - cooling-off;
  - self-exclusion;
  - account closure;
  - support escalation.
- [ ] Add terms, privacy policy, risk disclosures, dispute process, and support flows reviewed by counsel.
- [ ] Add data-retention and deletion policy consistent with legal obligations and recovery needs.
- [ ] Add operational procedures for suspicious activity, chargebacks/complaints, subpoenas, and emergency shutdown.

### P6: External Review, Staged Launch, And Operations

- [ ] Complete internal threat model:
  - withheld reveal;
  - stale-state broadcast;
  - server equivocation;
  - client/server desync;
  - player data loss;
  - mempool pinning;
  - fee spikes;
  - signer compromise;
  - database rollback;
  - malicious frontend build.
- [ ] Complete external reviews:
  - Bitcoin transaction/script review;
  - Rust/server security review;
  - frontend/web security review;
  - compliance/legal launch review.
- [ ] Run staged environments in order:
  - local simulation;
  - regtest broadcast;
  - signet read-only;
  - signet low-value broadcast;
  - limited private beta;
  - production only after sign-off.
- [ ] Add incident response:
  - severity levels;
  - on-call ownership;
  - halt deposits/rounds switch;
  - emergency dispute broadcast plan;
  - player notification templates.
- [ ] Add operational dashboards:
  - open channels;
  - funds at risk;
  - pending funding txs;
  - CSV windows;
  - failed rounds;
  - signer errors;
  - node health;
  - wallet balances.
- [ ] Add post-launch guardrails:
  - bug bounty;
  - dependency update cadence;
  - periodic key rotation test;
  - periodic restore drill;
  - regular security review.

### Immediate Next Tasks In Order

- [ ] Replace ad hoc JSON and query strings with shared `serde` DTOs and versioned protocol messages.
- [ ] Remove demo assumptions from server state and make demo/regtest/signet modes impossible to confuse.
- [ ] Add property tests for payout/accounting/state/randomness invariants.
- [ ] Choose and integrate the real Rust Bitcoin transaction stack.
- [ ] Replace transaction templates with concrete transactions and script/witness test vectors.
- [ ] Build the regtest harness and prove joint funding plus cooperative close.
- [ ] Prove unilateral settle, no-reveal timeout, and revoked-state punishment on regtest.
- [ ] Add durable persistence for channel state and signed transaction inventory.
- [ ] Add idempotency, replay protection, and crash recovery tests.
- [ ] Move casino signing behind a signer abstraction.
- [ ] Add local browser verification of payout tables and settlement proofs.
- [ ] Start legal/compliance review before designing real deposit/withdrawal UX.

## Proposed Rust Workspace

- [x] Create an initial Cargo workspace with these crates:
  - `roulette-core`: pure deterministic game logic, payout tables, payout classes, randomness commitments, balance accounting, and invariant checks.
  - `roulette-protocol`: typed state machine for channel setup, round negotiation, signature exchange, reveal flow, settlement, revocation, and dispute flow.
  - `roulette-server`: HTTP/WebSocket server for sessions, persistence, casino automation, regtest wallet/node integration, and serving the client app.
- [x] Add the later implementation crates:
  - `roulette-bitcoin`: Taproot script generation, transaction templates, sighash/signature flow, revocation key derivation, timeout outputs, anchors, and regtest integration.
- [x] Add the remaining implementation crates:
  - `roulette-client`: Rust-owned browser UI shell, currently rendered server-side without a WASM framework.
  - `roulette-tests`: integration tests for the casino-server/player-browser user story.
- [ ] Keep shared types serializable with `serde` and versioned at the protocol boundary.
- [x] Keep all consensus-sensitive logic out of the UI and server handlers; handlers should orchestrate calls into shared crates.

Current implementation slice:

- [x] Scaffold a std-only Rust workspace that can compile without network access.
- [x] Implement `roulette-core` for joint funding validation, roulette bets, payout tables, payout classes, round accounting, and preimage commitments.
- [x] Implement `roulette-protocol` for casino-server/player-browser session state and round previews.
- [x] Implement `roulette-server` as a minimal casino HTTP server with a browser UI and JSON preview endpoints.
- [x] Implement `roulette-bitcoin` as a std-only enforcement inventory and script/transaction template planner.
- [x] Implement `roulette-client` as the Rust-rendered browser app shell served by `roulette-server`.
- [x] Move the default browser UI toward a casino-first roulette table with visible balance, total stake, recent rolls, one primary Play action, and protocol details tucked into Cashier/Fairness/Recovery/technical drawers.
- [x] Implement `roulette-tests` integration coverage for joint funding, round preview, enforcement inventory, reveal, settlement, and selected payout class.
- [ ] Defer real Bitcoin signing/broadcasting, WASM client framework selection, persistence, and regtest transaction broadcasting until the template inventory is hardened.

## Review Log

### 2026-05-05 UI Continuation

- [x] Updated the Rust-rendered HTML/CSS to use a casino top bar, quick stats, result history, and drawer-based information architecture.
- [x] Updated client-side round flow copy so the default experience says `Play`, `Spinning`, `Paid`, and `Recovery` instead of exposing commitment/reveal protocol steps.
- [x] Preserved advanced controls and protocol proof/debug surfaces behind expandable sections for development and verification.
- [x] Updated the client HTML smoke test to lock the new player-facing labels and required DOM anchors.
- [x] Verify the refreshed UI in the in-app browser after restarting the local server.

### 2026-05-05 UI Simplification

- [x] Removed top-level Cashier/Fairness/Recovery navigation from the default header so the first screen focuses on balance and roulette play.
- [x] Hid developer-only odds refresh, manual round controls, timeline, and action hints from the normal play path.
- [x] Collapsed cashier, fairness proof, recovery, testnet, and developer details under one optional `Proof & recovery` section.
- [x] Hid table limit/test fields from the normal betting flow.
- [x] Verify the simplified UI in the in-app browser after restarting the local server.

## Technology Choices To Verify

- [ ] Choose the Rust Bitcoin stack after checking current APIs:
  - likely `bitcoin`, `secp256k1`, `bdk_wallet` or direct Bitcoin Core RPC, `bitcoincore-rpc`, and Miniscript only if it does not obscure custom Tapscript needs.
- [ ] Choose the server stack:
  - likely `axum` with `tokio`, `tower-http`, `serde`, `sqlx` or `redb`, and WebSocket support for live round updates.
- [ ] Choose the Rust client stack:
  - prefer Leptos if server-side rendering or shared routing matters;
  - prefer Dioxus or Yew if the app is a self-contained WASM client.
- [ ] Check current crate docs before implementation if any transaction, Taproot, PSBT, or WASM API is uncertain.

## Milestone 1: Deterministic Protocol Core

- [x] Define domain types:
  - parties, sat amounts, channel balances, bond amounts, roulette outcomes, bets, betting pattern, payout table, payout class, preimage commitment, round id, state id.
- [x] Implement roulette betting primitives:
  - straight-up, color, parity, dozen, column, split/street/corner/line if desired, and custom outcome sets.
- [x] Implement payout table derivation:
  - compute `S`, `gross_payout[0..36]`, `Gmax`, `L`, `risk_pot`, `game_pot`, `base_A`, `base_B`.
- [x] Implement payout class grouping:
  - group outcomes by equal gross payout;
  - verify every outcome belongs to exactly one class;
  - choose complement membership checks where cheaper.
- [x] Implement randomness commitments:
  - configurable `BASE`, default 12 for protocol parity and 32 for conservative mode;
  - preimage generation where `len(R) = BASE + share`;
  - roll calculation `(a_share + b_share) mod 37`.
- [ ] Add property tests for:
  - payout class partitioning;
  - balance conservation;
  - roll uniformity when one share is uniform;
  - invalid preimage length rejection;
  - all protocol invariants from the design doc.

## Milestone 2: State Machine And Wire Protocol

- [x] Model channel lifecycle:
  - created, funding proposed, jointly funded, confirmed, open, round proposed, round signed, round revealed, settlement pending, settled, revoked, disputed, closed.
- [x] Model joint-funding messages:
  - casino funding terms and contribution amount;
  - player funding contribution amount;
  - player and casino funding keys;
  - player and casino funding inputs;
  - funding PSBT or equivalent interactive funding transaction;
  - final funding transaction id and confirmation state.
- [x] Model cooperative round messages:
  - casino commitment `C_B`;
  - player commitment `C_A`;
  - betting pattern proposal;
  - computed accounting summary;
  - signature/enforcement bundle exchange;
  - reveal messages;
  - new balance confirmation;
  - revocation secret exchange.
- [x] Define strict transition validation:
  - no revocation before the next state is fully enforceable;
  - no reveal before both parties hold all required signatures;
  - no balance update unless both preimages validate and the payout class matches the roll.
- [ ] Implement message schemas with `serde` and stable protocol versioning.
- [ ] Add replay and out-of-order message tests.

## Milestone 3: Bitcoin Transaction And Script Engine

- [x] Generate funding output and per-state keys:
  - jointly funded 2-of-2 funding path using player and casino contributions;
  - per-state funding, settlement, revocation, and payout keys;
  - avoid signature reuse across states and leaves.
- [x] Compile `LENCOM(C, BASE, BASE_PLUS_37)` into Tapscript.
- [x] Compile roll calculation script:
  - verify both preimages;
  - compute conditional subtraction for modulo 37.
- [x] Compile payout-class membership checks:
  - preserve roll correctly with the `OP_OVER` pattern;
  - support singleton, direct set, and complement checks.
- [ ] Build Taproot trees weighted by payout class probability:
  - frequent classes closer to the root;
  - deterministic output for identical inputs.
- [x] Generate unilateral commitment transactions:
  - `txA_N` and `txB_N`;
  - base outputs;
  - `game_A0` and `game_B0`;
  - delayed/revocable broadcaster outputs.
- [x] Generate reveal transactions:
  - `A_reveal_tx: game_A0 -> game_A1`;
  - `B_reveal_tx: game_B0 -> game_B1`;
  - enforce exact expected descendant output.
- [x] Generate settlement transactions per payout class:
  - `settle_A_class_0..k`;
  - `settle_B_class_0..k`;
  - output amounts committed by signatures.
- [x] Generate timeout and revocation spend paths:
  - no-reveal timeouts at both game stages;
  - revocation sweep paths for stale commitments and descendants;
  - delayed local outputs for every broadcaster payout descendant.
- [x] Add anchor or CPFP fee-bump support before relying on timeout security.
- [ ] Add script simulation tests for every branch and witness order.

## Milestone 4: Regtest Harness

- [ ] Run Bitcoin Core in regtest for integration tests.
- [ ] Create test wallets for player and casino.
- [ ] Build and broadcast a joint-funding transaction with inputs from both player and casino.
- [ ] Confirm the jointly funded 2-of-2 channel output and verify initial channel balances.
- [ ] Broadcast and verify cooperative-close, unilateral-reveal-settle, no-reveal-timeout, and revoked-state-punishment paths.
- [ ] Test same-block or rapid-descendant revoked-state attempts.
- [ ] Test fee-spike scenarios and CPFP/anchor recovery.
- [ ] Assert final wallet balances match the protocol accounting after fees.

## Milestone 4b: Signet Integration

- [x] Add opt-in signet runtime configuration for the casino server.
- [x] Expose signet status in the server API without enabling broadcasts.
- [x] Query Bitcoin Core read-only JSON-RPC for signet chain height, sync status, and wallet status when configured.
- [x] Render signet readiness in the browser.
- [x] Run local Bitcoin Core on signet with a project-local datadir.
- [x] Create/load the `roulette-casino` signet wallet.
- [x] Expose a real wallet-backed casino signet deposit address endpoint.
- [x] Render a browser action to derive/cache the casino signet deposit address.
- [x] Run every currently implemented server/browser protocol case with the casino server connected to live signet RPC.
- [ ] Keep signet in read-only mode until concrete transaction serialization, signing, fee policy, and adversarial tests are complete.
- [x] Add tests for missing and configured signet settings.

## Milestone 5: Server

- [ ] Implement `roulette-server` with `axum`.
- [ ] API endpoints:
  - create/join session;
  - propose channel parameters;
  - propose casino funding contribution;
  - submit player funding contribution and funding input data;
  - coordinate joint channel funding on regtest;
  - propose bet;
  - exchange commitments;
  - exchange signature bundles;
  - reveal;
  - settle;
  - initiate dispute;
  - inspect channel state and transaction graph.
- [x] Demo API endpoints:
  - `/api/round/propose`;
  - `/api/round/player-commit`;
  - `/api/round/player-reveal`;
  - `/api/round/casino-reveal`;
  - `/api/enforcement`.
  - `/api/dispute`.
- [x] Remove legacy one-click `/api/demo-settle` shortcut so the demo follows the protocol stages.
- [x] Expose phase-aware action hints from `/api/session`.
- [x] Render the current next protocol actions in the browser UI.
- [x] Expose joint funding details from `/api/session`.
- [x] Render player/casino funding contributions, fee reserves, channel balances, funding txid, and demo funding keys in the browser.
- [x] Add tests for joint funding visibility in server JSON and client HTML.
- [x] Disable protocol actions in the browser unless they are valid for the current channel phase.
- [x] Render a compact round timeline for open, proposed, signed, revealed, and settled phases.
- [x] Add client tests for staged control wiring.
- [x] Expose an in-memory protocol transcript for the demo session.
- [x] Render the protocol transcript in the browser.
- [x] Add tests for transcript visibility across the staged route flow.
- [x] Persist the latest settled round result in demo server state.
- [x] Expose latest result from `/api/session`.
- [x] Render a persistent Latest Result panel in the browser.
- [x] Include settlement proof data with commitments, shares, preimage lengths, and roll formula.
- [x] Render Settlement Proof in the browser.
- [x] Persist the browser-held player preimage in `sessionStorage` after player commit.
- [x] Restore the player preimage after reload so the browser can still reveal.
- [x] Render browser-held secret status and clear it after open/settled phases.
- [x] Include the settled payout class in latest result state.
- [x] Render the winning payout class and its outcome set in the browser.
- [x] Expose per-round player/casino solvency requirements and margins in preview/propose JSON.
- [x] Render a Solvency Check panel in the browser before player commitment.
- [x] Render settlement leaves from the enforcement inventory, including payout class, gross payout, outcomes, and script template.
- [ ] WebSocket events:
  - session joined;
  - bet changed;
  - commitment received;
  - signatures ready;
  - reveal received;
  - roll computed;
  - balance updated;
  - dispute transaction broadcast;
  - timeout height countdown.
- [ ] Persistence:
  - channel state snapshots;
  - unsigned/signed transaction inventory;
  - revocation secrets;
  - preimages and commitments;
  - audit log of protocol messages.
- [ ] Protect server-held secrets:
  - isolate casino key material;
  - encrypt persisted secrets or use a dev-only warning until proper key storage exists.
- [ ] Add idempotency keys for all protocol-changing endpoints.
- [ ] Make the server's role explicit in code and UX: it is the casino counterparty, not a neutral relay.

## Milestone 6: Rust/WASM Client

- [x] Build `roulette-client` as a Rust-owned browser UI shell sharing the server workspace.
- [ ] Upgrade `roulette-client` to a Rust WASM app sharing `roulette-core` and protocol message types directly in the browser.
- [ ] Main screens:
  - channel setup and joint regtest funding;
  - balance and risk summary;
  - roulette table bet builder;
  - payout table preview;
  - round state timeline;
  - reveal/roll/result screen;
  - dispute inspector with transaction graph.
- [ ] Client-side validation:
  - verify the joint funding transaction pays the expected 2-of-2 output;
  - verify initial player/casino balances match both funding contributions after fees;
  - prevent impossible bets;
  - show `S`, `Gmax`, `L`, bonds, risk pot, and game pot before signing;
  - verify server-provided payout tables and state transitions locally.
- [ ] Keep signing boundaries explicit:
  - if the browser holds player keys in demo mode, label it as regtest-only;
  - longer term, support external signer or wallet integration.
- [ ] Use WebSocket updates to keep both parties synchronized.

## Milestone 7: Verification And Security Review

- [x] Unit tests for deterministic core logic and template inventories.
- [ ] Property tests for accounting, payout classes, and state transitions.
- [ ] Script branch tests for every generated Tapscript leaf.
- [ ] Regtest integration tests for every cooperative and adversarial path.
- [ ] Mutation or fuzz tests for malformed protocol messages and invalid witnesses.
- [ ] Review all dust, fee, CSV, and package relay assumptions.
- [ ] Produce a threat model covering:
  - withheld reveals;
  - stale-state broadcast;
  - same-block descendant escape attempts;
  - server equivocation;
  - client/server state desynchronization;
  - mempool pinning;
  - data loss and watchtower requirements.
- [ ] Do not enable signet/mainnet until the regtest suite proves each invariant and an external reviewer has inspected the transaction graph.

## Implementation Order

- [x] Phase 1: `roulette-core` with tests and no Bitcoin transaction generation.
- [x] Phase 2: `roulette-protocol` state machine and JSON/WebSocket message schemas.
- [x] Phase 3: minimal `roulette-server` serving mocked rounds from the real core.
- [x] Phase 4: Rust-owned client shell for session UX and payout validation display.
- [ ] Phase 4b: Rust/WASM client for local browser-side payout validation.
- [x] Phase 5: `roulette-bitcoin` transaction/script compiler templates.
- [ ] Phase 5b: concrete Bitcoin transaction/script compiler with script simulation.
- [ ] Phase 6: regtest harness and end-to-end dispute paths.
- [ ] Phase 7: replace mocked server flows with real signature and transaction inventory.
- [ ] Phase 8: adversarial tests, fee-bump modeling, docs, and review hardening.

## Completion Plan: Real Webapp And Real Signet/Regtest Protocol

### Product Target

The finished app should feel like an online roulette game backed by a verifiable Bitcoin channel, not like a protocol debugger. The first viewport should show the playable roulette table, chip rack, balances, round state, and result history. Protocol details should be available in side panels and expandable inspectors, but the primary action loop should be: fund channel, choose chips, place bets on a real roulette layout, review risk, commit, reveal, see spin/result, repeat or dispute.

### UX Milestone A: Casino-Quality Roulette Table

- [x] Automatic UX slice:
  - make bet preview update automatically after table/chip/bond changes;
  - add a single primary Play Round action that runs propose, player commit, player reveal, and casino reveal for the normal happy path;
  - keep manual protocol buttons available only as advanced controls;
  - show concise progress states during automatic play so the user sees what is happening without learning endpoint names;
  - prevent double-submits while a round is running.
- [x] Current implementation slice:
  - add a real roulette table and chip rack to the existing Rust-owned client shell;
  - replace the old red/straight-17 numeric-only bet flow with typed table bet submission;
  - support straight-up, red/black, odd/even, low/high, dozens, and columns in the first polished table;
  - keep split/street/corner/line hit zones as the next table refinement after the base layout is verified;
  - verify the table with unit tests, API tests, and the in-app browser.
- [ ] Replace the numeric stake form with a proper roulette table surface:
  - European single-zero layout with `0` at the head and rows `1-36` in the standard 3-column grid;
  - outside bets for red/black, odd/even, low/high, dozens, and columns;
  - support straight-up bets first, then split/street/corner/line hit zones after the table grid is stable;
  - red/black/green cell styling matching roulette conventions, with legible numbers and strong mobile scaling.
- [ ] Add a chip rack:
  - selectable chip denominations;
  - active chip highlighted;
  - undo, clear, repeat previous, and double bet controls using icon buttons;
  - total stake shown continuously.
- [ ] Add chip placement behavior:
  - clicking a number/outside-bet places the active chip;
  - repeated clicks stack chips;
  - right click or dedicated remove mode removes one chip from a bet;
  - stacked chips show compact denominations/count without resizing the board.
- [ ] Add bet slip and risk summary:
  - grouped bet list with label, stake, covered outcomes, and gross payout;
  - max gross payout, casino liability, required player/casino bonds, and remaining margins;
  - clear warning if the bet cannot be supported by current channel balances.
- [ ] Add round presentation:
  - roulette wheel/result strip with recent rolls;
  - current phase indicator that maps protocol states to player-friendly copy;
  - settlement result highlights winning cells and winning chips;
  - failed/timeout/dispute states shown as actionable alerts, not raw logs.
- [ ] Keep protocol/debug panels secondary:
  - Signet status, settlement proof, enforcement inventory, dispute inspector, and transcript move to tabs/drawers below or beside the main table;
  - default view stays focused on playing and verifying the next action.
- [ ] Browser verification:
  - desktop and mobile screenshots prove the table is readable, non-overlapping, and usable;
  - Playwright/browser tests cover chip selection, table placement, undo, clear, preview, commit/reveal, and result highlighting;
  - no text spills out of cells/buttons at mobile widths.

### UX Milestone B: Rust-Shared Client Architecture

- [ ] Choose and document the Rust WASM frontend stack after checking current docs:
  - likely Leptos for Rust-first components and shared types;
  - keep the current server-rendered shell only as a bootstrap if migration risk is high.
- [ ] Introduce shared serializable protocol/UI DTOs:
  - move stable request/response shapes into shared crates;
  - add protocol versioning and migration-safe JSON;
  - remove ad hoc string-built JSON from critical endpoints.
- [ ] Run roulette-table bet construction through shared Rust logic:
  - UI hit zones produce typed `Bet`s;
  - browser locally recomputes payout table and solvency from server state;
  - server rejects any mismatch between submitted bet pattern and client preview.
- [ ] Add frontend state tests:
  - bet builder produces correct outcome sets for every supported table area;
  - payout table from UI bets matches `roulette-core`;
  - reload restores safe client state without losing unrevealed player secrets.

### Protocol Milestone C: Concrete Bitcoin Engine

- [ ] Replace `roulette-bitcoin` templates with concrete Bitcoin data structures:
  - use current `bitcoin`/`secp256k1` APIs after documentation check;
  - model funding output, Taproot trees, control blocks, witnesses, sighashes, and PSBTs;
  - keep deterministic test vectors for every generated transaction.
- [ ] Build weighted Taproot trees:
  - settlement classes ordered by expected probability/cost;
  - deterministic output for identical inputs;
  - tests pin script leaves, merkle roots, and control block paths.
- [ ] Implement signature flow:
  - funding PSBT with player and casino inputs;
  - commitment, reveal, settlement, timeout, revocation, and anchor/CPFP transactions;
  - player and casino signature exchange before any revocation is accepted.
- [ ] Add script and witness simulation:
  - every settlement class succeeds for its matching roll and fails for non-members;
  - no-reveal timeout paths respect CSV;
  - revoked-state punishment spends all protected stale outputs;
  - malformed preimages, wrong commitments, wrong payout class, wrong witness order, and dust outputs fail.
- [ ] Add fee policy:
  - dust checks for all outputs;
  - package/anchor strategy for timeout safety;
  - fee reserves reflected in both UI and protocol state;
  - fee spike tests demonstrate recoverability.

### Protocol Milestone D: Regtest First, Then Signet Broadcasts

- [ ] Build a regtest harness before enabling signet broadcasts:
  - start isolated Bitcoin Core regtest;
  - create player and casino wallets;
  - mine funds and confirmations;
  - broadcast joint funding transaction from both parties' inputs;
  - assert channel funding output and initial balances.
- [ ] Run all cooperative and adversarial paths on regtest:
  - cooperative close;
  - player-started unilateral reveal/settle;
  - casino-started unilateral reveal/settle;
  - player no-reveal timeout;
  - casino no-reveal timeout;
  - stale commitment punishment;
  - same-block descendant/revocation race;
  - CPFP/anchor recovery.
- [ ] Promote to signet only after regtest passes:
  - keep `BITCOIN_ROULETTE_SIGNET_ALLOW_BROADCAST=0` by default;
  - require explicit UI and env confirmation for signet broadcasts;
  - expose exact transaction ids, confirmation state, and fee paid in the app;
  - run the same case matrix on signet with low-value test funds.

### Server Milestone E: Production-Shaped Casino Server

- [ ] Move from the hand-rolled HTTP server to `axum`/`tokio` after dependency/API check.
- [ ] Add persistence:
  - channel state snapshots;
  - signed transaction inventory;
  - revocation secrets;
  - preimages/commitments;
  - idempotency keys;
  - append-only audit log.
- [ ] Add WebSockets:
  - live phase updates;
  - countdowns for confirmations and CSV windows;
  - result and balance updates;
  - dispute/broadcast status.
- [ ] Add server-side key handling:
  - isolate casino key material;
  - clear dev-only warnings for browser-held player keys;
  - define external signer/wallet path for non-demo usage.

### Completion Acceptance Criteria

- [ ] A player can use the browser like a normal roulette app: pick chips, place bets directly on a roulette table, preview risk, play a round, and see the result without reading protocol internals.
- [ ] The browser locally verifies payout math and rejects mismatched server data.
- [ ] Regtest broadcasts prove every cooperative and adversarial transaction path.
- [ ] Signet broadcasts are enabled only after regtest parity, explicit operator opt-in, and UI warnings.
- [ ] All major flows have automated tests plus browser screenshots for desktop and mobile.
- [ ] The app clearly distinguishes demo/testnet safety from anything involving real funds.

## Open Questions

- [ ] Should the browser ever hold player private keys, even on regtest, or should signing be delegated to a local helper/external wallet from day one?
- [ ] Which Rust WASM framework best matches the desired UX and deployment style?
- [ ] What minimum bond and fee reserve policy should the demo enforce?
- [ ] Should the conservative `BASE = 32` be the default in code even though the document uses `BASE = 12` as the sketch default?
- [ ] Should the first release include full split/street/corner roulette bets, or start with arbitrary outcome-set bets plus common named bets?
- [ ] For the first proper table UI, should split/street/corner/line hit zones ship immediately, or should the first polished version support straight-up plus outside bets and add inside multi-cell bets next?

## Review Section

- Plan created from `roulette_payment_channel_protocol (1).md`.
- Production roadmap revision:
  - added an authoritative priority order above the older milestone list;
  - P0/P1/P2 now block any real broadcast or real-money launch until demo assumptions are removed, real Bitcoin transactions are proven on regtest, durable state/recovery exists, and signing/key boundaries are hardened;
  - added explicit compliance/legal/responsible-gaming and operations gates so technical readiness cannot be confused with production launch permission;
  - added immediate next tasks in dependency order, starting with shared `serde` DTOs and mode separation before transaction-engine work.
- UX roadmap revision:
  - expanded P4 around a regular online-casino experience where the roulette table, chips, balance, result history, cashier, and one primary Play action dominate the default UI;
  - protocol details are planned as secondary fairness, history, recovery, and advanced technical drawers instead of default player-facing panels;
  - added casino-style information architecture, roulette animation/result states, complete betting hit zones, cashier UX, fairness proof UX, recovery UX, screenshot acceptance cases, and user-test criteria.
- P0 production-readiness implementation:
  - added a typed runtime mode enum for `demo`, `regtest`, `signet`, and `real-value`;
  - added explicit feature gates for demo simulation, regtest broadcast, signet broadcast, and real-value mode;
  - `/api/session` now exposes runtime mode and broadcast gates so the client and tests can see whether broadcasts are possible;
  - the browser shows concise `App mode` and `Broadcasts` safety signals in the funding/status area;
  - tests verify demo mode does not allow broadcast and signet broadcast permission does not imply regtest/mainnet permission.
  - added idempotency-key replay protection for state-changing round endpoints;
  - tests verify repeated `idempotency_key` calls replay cached responses without duplicating protocol events and that keys are scoped per endpoint.
- Implemented first std-only Rust slice:
  - workspace root `Cargo.toml`;
  - `crates/roulette-core` for joint funding validation, bets, payout tables/classes, accounting, SHA256 commitments, and roll derivation;
  - `crates/roulette-protocol` for casino-server/player-browser channel state and round settlement flow;
  - `crates/roulette-server` for a minimal casino HTTP server, browser UI, `/api/session`, `/api/preview`, and `/api/reset`.
- Continued implementation:
  - `crates/roulette-bitcoin` for deterministic enforcement inventory templates;
  - preview JSON now includes funding output, commitment templates, settlement leaves, settlement transaction counts, timeout paths, revocation path counts, and invariants;
  - browser UI now shows an enforcement inventory panel.
- Continued implementation:
  - `crates/roulette-client` now owns the Rust-rendered HTML/CSS/browser script;
  - `roulette-server` now serves `roulette_client::index_html()` instead of owning the UI directly;
  - `crates/roulette-tests` adds integration tests for the primary user story and protocol/bitcoin inventory consistency.
- Continued implementation:
  - server now exposes staged round endpoints for propose, player commit, player reveal, casino reveal/settle, and current enforcement inventory;
  - client UI now presents the protocol flow as separate actions instead of only one-click demo settlement;
  - staged flow now accepts a browser-held `player_commitment` first and a `player_preimage` only at reveal time;
  - client JavaScript generates the demo player preimage in the browser with `crypto.getRandomValues`, hashes it with WebCrypto SHA-256, and keeps it in page memory until reveal.
- Continued implementation:
  - removed the legacy one-click `/api/demo-settle` route;
  - added server route tests for staged settlement, missing preimage rejection, and confirming the shortcut route is gone.
- Continued implementation:
  - `roulette-bitcoin` now produces a dispute inventory for player-started and casino-started unilateral branches;
  - server exposes `/api/dispute` for the active round;
  - client UI includes a dispute inspector for commitment, reveal, timeout, and revocation templates;
  - tests cover dispute inventory generation, pre-round dispute rejection, and active-round dispute JSON.
- Continued implementation:
  - `roulette-protocol` now maps each channel phase to explicit action hints;
  - `/api/session` returns those hints so the browser can guide the player through the staged protocol;
  - `roulette-client` renders a Next Actions panel that changes from propose, to player commit, to player reveal, to casino reveal.
- Continued implementation:
  - `/api/session` now includes joint funding details: both contributions, both fee reserves, input counts/totals, funding output value, and demo 2-of-2 keys;
  - `roulette-client` renders a Joint Funding panel before the betting controls so the player can inspect both channel contributions and the post-reserve balances.
- Continued implementation:
  - browser controls now enable only actions valid for the current channel phase;
  - `roulette-client` renders a compact round timeline covering channel open, casino committed, player committed, player revealed, and round settled.
- Continued implementation:
  - server keeps an in-memory protocol transcript for the demo session;
  - `/api/session` returns funding, opening, commitment, reveal, and settlement events;
  - `roulette-client` renders the transcript so the player can inspect the staged casino/player messages.
- Continued implementation:
  - server persists the latest settled demo round result;
  - `/api/session` exposes the latest result with round id, roll, gross payout, and post-settlement balances;
  - `roulette-client` renders a Latest Result panel that survives browser reloads.
- Continued implementation:
  - latest result now includes a settlement proof with player/casino commitments, encoded shares, preimage lengths, and roll formula;
  - `roulette-client` renders a Settlement Proof panel next to the persistent latest result.
- Continued implementation:
  - browser stores the player preimage in `sessionStorage` after Player commit;
  - browser restores the preimage after page reload so Player reveal can still complete;
  - browser clears the stored preimage when the channel returns to open/settled phases.
- Continued implementation:
  - latest result now includes the winning payout class index, gross payout, and outcome set;
  - `roulette-client` renders a Winning Payout Class panel so the player can connect the roll to the settlement class.
- Continued implementation:
  - preview/propose JSON now includes player/casino required funds and remaining margins;
  - `roulette-client` renders a Solvency Check panel before the player commits randomness.
- Continued implementation:
  - `roulette-client` renders settlement leaves from the enforcement inventory so the player can inspect payout classes before committing.
- Continued implementation:
  - `roulette-server` now has opt-in signet runtime configuration via `BITCOIN_ROULETTE_SIGNET_*` environment variables;
  - `/api/signet/status` performs read-only Bitcoin Core JSON-RPC calls when configured, reports chain, block/header height, sync progress, IBD status, and optional wallet status without exposing RPC credentials;
  - `roulette-client` renders a Signet Status panel that shows disabled/configured/connected/read-only state.
- Local signet node:
  - started `bitcoind -signet` with datadir `.bitcoin-signet`;
  - created/loaded wallet `roulette-casino`;
  - restarted `roulette-server` with signet RPC env vars;
  - implemented `/api/signet/deposit-address`, which calls the Bitcoin Core wallet RPC `getnewaddress` and caches the returned casino address;
  - browser can request/display the wallet-backed casino signet deposit address.
- Continued signet hardening:
  - fixed the std-only Bitcoin Core RPC reader to wait for the declared HTTP `Content-Length` instead of treating an early empty `WouldBlock` read as a permanent status failure;
  - added coverage for partial RPC responses so `/api/signet/status` remains reliable while the local signet node is busy syncing.
- Continued product UI implementation:
  - `roulette-client` now renders a European-style roulette table with `0`, standard `1-36` grid, outside bets, red/black/green cells, chip rack, bet slip, undo, clear, repeat, and double controls;
  - table clicks build typed bets instead of writing old numeric red/straight fields;
  - `roulette-server` accepts encoded table bets for straight-up, red/black, odd/even, low/high, dozens, and columns;
  - preview/propose now run against the table bet payload when present, while the legacy red/straight query remains as a compatibility fallback.
- Continued automatic UX implementation:
  - added a primary `Play Round` button that runs preview, propose, player commit, player reveal, and casino reveal as one normal player action;
  - moved manual propose/commit/reveal/casino reveal buttons behind `Advanced protocol controls`;
  - table, bond, and share changes schedule automatic preview refreshes;
  - play controls are disabled while a round is running to prevent double-submits;
  - progress text describes player-friendly states instead of endpoint names.
- Verification run: `cargo test` passed with 39 tests and no warnings.
- Local server verification:
  - `cargo run -p roulette-server -- 127.0.0.1:8080` starts the casino webapp;
  - `GET /api/session` returns an open casino/player session with demo joint-funding balances;
  - `GET /api/preview` returns round accounting, payout table, payout classes, and casino commitment JSON.
  - staged flow verified with `/api/round/propose`, `/api/round/player-commit`, `/api/round/player-reveal`, `/api/enforcement`, and `/api/round/casino-reveal`;
  - demo settlement returned roll 17, gross payout 18,000 sats, player balance 115,500 sats, and casino balance 132,500 sats;
  - staged flow re-verified with a browser-equivalent commitment/preimage pair supplied over API parameters instead of server-side player preimage storage;
  - `/api/dispute` verified on an active round; it returns player-started and casino-started dispute branches plus revoked-state punishment templates;
  - `/api/session` verified across open, round proposed, round signed, and round revealed phases; action hints update for propose, player commit, player reveal, and casino reveal;
  - in-app browser verified the staged UI flow: propose round, inspect dispute, player commit, player reveal, and casino reveal;
  - in-app browser verified the Joint Funding panel shows 100,000 sats player funding, 150,000 sats casino funding, 250,000 sats funding output, demo 2-of-2 keys, and 99,000/149,000 sats post-reserve balances;
  - in-app browser verified button states across phases:
    open enables preview/propose only;
    proposed enables preview/commit/dispute;
    signed enables preview/reveal/dispute;
    revealed enables preview/casino reveal/dispute;
    settled enables preview/propose.
  - in-app browser verified the Protocol Transcript starts with funding/open events and appends round proposed, player commit, player reveal, and casino reveal settlement events.
  - in-app browser verified Latest Result starts empty, fills after settlement with roll 17, 18,000 sats gross payout, and 115,500/132,500 sats balances, and remains visible after page reload.
  - in-app browser verified Settlement Proof starts empty, then shows `(10 + 7) mod 37 = 17`, player/casino shares, preimage lengths, and both commitments after settlement.
  - in-app browser verified the player can commit, reload the page, restore the browser-held preimage from `sessionStorage`, reveal successfully, and clear the secret after settlement.
  - in-app browser verified Winning Payout Class starts empty, then shows class 2, 18,000 sats, and outcome set `[17]` after settlement.
  - in-app browser verified Solvency Check shows player required 3,500 sats, casino required 18,500 sats, player margin 95,500 sats, and casino margin 130,500 sats.
  - in-app browser verified settlement leaves render `settle_class_0`, `settle_class_1` for 2,000 sats, and `settle_class_2` for the 18,000-sat straight-17 class.
  - `GET /api/signet/status` verified with signet disabled by default, read-only mode enabled, RPC credentials redacted, and read-only chain/wallet status fields present;
  - in-app browser verified the Signet Status panel shows disabled/read-only state plus live-status fields for blocks, headers, IBD, and wallet.
  - after starting local signet, `GET /api/signet/status` verified `connected: true`, `chain: signet`, wallet `roulette-casino` loaded, read-only mode enabled, and broadcasts disabled;
  - in-app browser verified Signet Status shows connected/read-only/wallet loaded state.
  - `GET /api/signet/deposit-address` verified a real wallet-backed signet address: `tb1q3tmwux63v0hp96x3qu742rgzlu2mwudsx47ym6`;
  - in-app browser verified the Create signet address action displays the casino signet deposit address and keeps broadcasts disabled.
  - signet rerun after RPC reader fix:
    `bitcoin-cli getblockchaininfo` verified local Core on `chain: signet` at block 267,960+ with IBD still true;
    `GET /api/signet/status` verified `status: connected`, wallet loaded, balance `0.00000000`, broadcasts disabled, and cached deposit address `tb1qexg9crve5vjzgya4uggluzjxxsk3l546wtxluc`;
    `GET /api/session` verified joint funding terms while signet-connected: player contribution 100,000 sats, casino contribution 150,000 sats, post-reserve balances 99,000/149,000 sats;
    `GET /api/preview` verified accounting, payout classes, solvency margins, and enforcement inventory while signet-connected;
    staged API flow verified while signet-connected: propose, enforcement, dispute, player commit, player reveal, casino reveal, final session;
    settlement verified outcome 17, gross payout 18,000 sats, player balance 115,500 sats, casino balance 132,500 sats, winning class 2 `[17]`, proof `(10 + 7) mod 37 = 17`;
    in-app browser verified the same live signet-connected state: connected/read-only/wallet loaded, deposit address visible, latest result visible, and settlement proof visible.
  - current live demo session left at `settled` after signet verification so the browser shows the verified result/proof.
  - roulette table UI verification:
    focused tests passed for the client shell and server table-bet parser;
    in-app browser verified the table, chip rack, bet slip, default 1,500-sat stake, and table labels render;
    in-app browser clicked Black and 2nd Dozen table bets and verified preview changed to stake 2,500 sats, max gross payout 20,500 sats, player required 4,500 sats, and casino required 20,000 sats;
    in-app browser ran propose, player commit, player reveal, and casino reveal from table-built bets, settling roll 17 with gross payout 20,500 sats and balances 117,000/131,000 sats.
  - automatic UX verification:
    in-app browser verified `Play Round`, automatic preview status, and `Advanced protocol controls` render;
    one click on `Play Round` completed preview, casino commitment, player commit, player reveal, casino reveal, settlement, result, and proof;
    automatic round settled roll 17, gross payout 18,000 sats, balances 115,500/132,500 sats, and proof `(10 + 7) mod 37 = 17`.
  - automatic UX bug fix:
    reproduced a confusing losing-round state where chips on non-17 outcomes correctly paid 0 sats, but the UI overwrote the accounting panel with zero/default settlement-response fields;
    fixed `casinoReveal` so settlement responses no longer clear the preview/accounting metrics;
    added explicit losing-round copy: roll not covered by a paying bet / zero-payout class.
  - randomness UX bug fix:
    reproduced that automatic rounds always rolled 17 because the browser generated random preimage bytes but kept the encoded player share fixed at 10;
    changed automatic play to choose a fresh browser-side random player share `0..36` for each round and display it as the last player randomness share;
    kept the casino demo share fixed for now, so a uniform player share is enough to vary the roll in this demo.
    in-app browser verified five automatic rounds produced varied rolls: 28, 20, 10, 9, and 33.
  - casino randomness bug fix:
    changed the casino server to generate a fresh OS-random preimage/share before every round proposal instead of reusing the old fixed demo casino share;
    settlement proofs now expose both a fresh browser/player share and a fresh casino share for each automatic round.
- Still intentionally deferred:
  - real Bitcoin transaction serialization and signatures;
  - regtest/signet node broadcasting of cooperative close, unilateral settlement, no-reveal timeout, and revoked-state punishment paths;
  - persistent storage;
  - WebSocket transport;
  - Rust WASM frontend framework and true browser-side Rust validation.
- The highest-risk engineering area is still the transaction/script compiler plus fee, timeout, and revoked-descendant behavior. The implementation keeps those out of the demo slice rather than pretending the mock flow is enforceable on-chain.
