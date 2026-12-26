# PoWer Play

A standalone PsiDE example for WebAssembly proof of work. The browser presents a reel game. The same project builds the site, background worker, miner module, client plugin, on-chain service and query service.

## Run this checkout’s tests

In a version of PsiDE with the **Tests** view, choose **Open from GitHub** and enter **gofractally/powerplay**. On Mac, choose **Clone with Git**. From the editor, open **Tests**, select this checkout under **Workspace** and choose **Run all**. Choose **Discover** to run an individual suite or case. PsiDE reads [the test manifest](tests/pside.json) and the tests from this checkout. No example bundle or deployment is required.

The 78 cases include the Wasm miner. The first run compiles the miner from this checkout. The tests use local inputs and submit no mining work to a network.

## Open in PsiDE

1. Use a PsiDE distribution containing the units SDK pinned in `pside.lock`, with web, query and WebAssembly worker support.
2. Choose **Open from GitHub**, enter **gofractally/powerplay**, select **main**, then **Clone with Git**.
3. Choose **Run in Home → Build & run in Home**. A clean rebuild verifies each release file before installation. The first run can take several minutes.
4. Open **Rewards** to inspect the network configuration. The private development chain starts unfunded. You can use practice mode without funding a round. Local points have no cash value.

The app uses `@pwp` for the service and `@pwp+1` for queries. Use a fresh development network if another package already owns these accounts. Installing the example does not start the faucet or fund a pot. Only the network operator can configure the service and fund its rounds. No PSI is earned on an unconfigured development chain.

## Local build

Set `APP` to the absolute path to PsiDE.app and run from the source folder. Choose a new output directory.

```sh
R="$APP/Contents/Resources"
"$R/runtime/node" "$R/lib/PsiDE/pside.mjs" build . --clean --out ../powerplay-release
"$R/runtime/node" "$R/lib/PsiDE/pside.mjs" verify ../powerplay-release --report json
```

## What to inspect

- `pside.json` declares the Rust compilation order, web entry point and worker. The SDK supplies pinned libraries, a WebAssembly compiler, SWC and Rollup.
- `ui/` holds the React interface, prepared queries and worker source. `site/` supplies the page, policy, typefaces and cabinet artwork.
- `rust/powerplay-generator` and `rust/powerplay-miner` build the round program and the browser module. The miner runs only after consent. A spin uses CPU time and battery. Stop a spin or hide the page to end it.
- `rust/pwp` validates proofs and assigns shares of a funded round. The application hooks include `workRound`, `workAt`, `proveWork`, `awardWork` and `pruneWork`. Each application must authenticate its own participants, define unique challenges and enforce its own reward policy.
- `rust/r-pwp` serves the query interface. The client plugin uses prepared queries and typed events. Regenerate the interface data when changing those types.

The service runs as ordinary transactions. Its proof of work does not choose block producers or determine chain consensus. A funded network decides which token and how much to allocate. Claims and submissions can use network resources.

Derived from the PowerPlay package in [gofractally/psibase](https://github.com/gofractally/psibase). See `rust/SOURCES.json` for the Rust source baseline and local changes. The standalone UI adds a consent step and uses the Home client library. Runtime assets include their accompanying license notices.

## Psibase workspace

This repository also supplies `packages/user/PowerPlay` in Psibase. That package pins this checkout at `app/` and links the original workspace paths to their sources here. Commit app changes here first, then advance the Psibase pin.

[Workspace documentation](platform/README.md) uses paths relative to the Psibase package. Run workspace builds there with its Cargo, Yarn and PSIO dependencies. For the UI, prepare the page queries as part of the workspace build and run `yarn build` and `yarn test` in `packages/user/PowerPlay/ui`. Files under `platform/` cover workspace adapters, tests and assets. TypeScript files specific to that environment use `.ts.in` or `.tsx.in` so PsiDE checks the standalone project separately. The workspace links expose their original TypeScript extensions.

The UI, worker, program generator and miner are shared. The workspace client builds the miner as a bare Wasm module. Its engine and service agree on the hash of the stored Brotli stream and the service supplies the inflated size to SetCode. Run `cargo build --release --target wasm32-unknown-unknown -p powerplay-miner` in the workspace and place `powerplay_miner.wasm` from the target output at `client-plugin/dist/miner.wasm` before running the engine tests.

The version of the PsiDE SDK pinned by this checkout has the earlier SetCode ABI. Its service and worker compare the raw module hash, and its service also provides application work tickets. Keep that service and engine paired. The native service retains its existing action and table layout. Before unifying these paths, update the SDK, check the service schema and rerun the miner and chain tests for both builds.
