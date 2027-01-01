# PoWer Play

A standalone PsiDE example for WebAssembly proof of work. The browser presents a reel game. The same project builds the site, background worker, miner module, client plugin, on-chain service and query service.

## Run this checkout’s tests

Open the `gofractally/powerplay` checkout in PsiDE and choose **Tests** → **Run all**. From the same folder, run `psidk test .` or list cases with `psidk test . --list`. Both runners use [tests/suite.json](tests/suite.json) and the sources in this checkout. No deployment is required.

The 116 cases are the page's 79, which include the Wasm miner, the 16 tests of the two Rust libraries and the service's 21 cases on a test chain. The first run compiles the miner from this checkout. The tests use local inputs and submit no mining work to a network.

## Open in PsiDE

1. Use a PsiDE distribution containing the units SDK pinned in `pside.lock`, with web, query and WebAssembly worker support.
2. Choose **Open from GitHub**, enter **gofractally/powerplay**, select **main**, then **Clone with Git**.
3. Choose **Run in Home → Build & run in Home**. A clean rebuild verifies each release file before installation. The first run can take several minutes.
4. Open **Rewards** to inspect the network configuration. The private development chain starts unfunded. You can use practice mode without funding a round. Local points have no cash value.

The app uses `@pwp` for the service and `@pwp+1` for queries. Use a fresh development network if another package already owns these accounts. Installing the example does not start the faucet or fund a pot. Only the network operator can configure the service and fund its rounds. No PSI is earned on an unconfigured development chain.

## Local build

Install the [PsiSDK](https://github.com/gofractally/psisdk) matching [pside.lock](pside.lock) and put `psidk` on your PATH. From this directory, choose a fresh output path outside the checkout.

```sh
psidk deps check .
psidk test .
psidk build . --profile release --out ../powerplay-release
psidk verify ../powerplay-release --report json
```

## What to inspect

- `app.toml` declares the Rust targets, web entry point and worker. The SDK supplies pinned libraries, a WebAssembly compiler, SWC and Rollup.
- `ui/` holds the React interface, prepared queries and worker source. `site/` supplies the page, policy, typefaces and cabinet artwork.
- `rust/powerplay-generator` and `rust/powerplay-miner` build the round program and the browser module. The miner runs only after consent. A spin uses CPU time and battery. Stop a spin or hide the page to end it.
- `rust/pwp` validates proofs and assigns shares of a funded round. The application hooks include `workRound`, `workAt`, `proveWork`, `awardWork` and `pruneWork`. Each application must authenticate its own participants, define unique challenges and enforce its own reward policy.
- `rust/r-pwp` serves the query interface. The client plugin uses prepared queries and typed events. Regenerate the interface data when changing those types.

The service runs as ordinary transactions. Its proof of work does not choose block producers or determine chain consensus. A funded network decides which token and how much to allocate. Claims and submissions can use network resources.

Derived from the PowerPlay package in [gofractally/psibase](https://github.com/gofractally/psibase). See `rust/SOURCES.json` for the Rust source baseline and local changes. The standalone UI adds a consent step and uses the Home client library. Runtime assets include their accompanying license notices.

