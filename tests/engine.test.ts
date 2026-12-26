// Compare the shipped reactor against a fixed local test vector and an
// independent evaluation of the same round program with Web Crypto.
import { sha256 } from "./digest";
import { suite } from "./spec";

import { fromHex, leadingZeroBits, toHex } from "../ui/miner/bytes";
import { engineFor, MAX_WINS, NOT_THE_ROUNDS, programOf } from "../ui/miner/engine";
import { rewardUnits } from "../ui/miner/payline";
import { ticketOf } from "../ui/miner/spin";

const artifacts = (globalThis as typeof globalThis & {
    __psideArtifacts?: Record<string, Uint8Array<ArrayBuffer>>;
}).__psideArtifacts;
const binary = artifacts?.["site/miner.wasm"];
const { describe, expect, it } = suite("engine", binary ? "" : "Build the release to provide site/miner.wasm");
let reactor: Promise<WebAssembly.Module> | undefined;
const moduleUnderTest = () => reactor ??= WebAssembly.compile(binary!);

const le64 = (value: bigint) => {
    const bytes = new Uint8Array(8);
    new DataView(bytes.buffer).setBigUint64(0, BigInt.asUintN(64, value), true);
    return bytes;
};
const text = (words: string) => new TextEncoder().encode(words);
const INPUT = text("powerplay/share-input/v1\0");
const FINAL = text("powerplay/share-final/v1\0");

const seed = Uint8Array.from({ length: 32 }, (_, at) => (at * 37) ^ 0xc3);

describe("the miner module", () => {
    it("imports only the two round functions and the six isolated WASI reactor hooks", async () => {
        const miner = await moduleUnderTest();
        expect(WebAssembly.Module.imports(miner).map(i => i.module + "." + i.name + ":" + i.kind).sort()).toEqual([
            "round.output_hi:function",
            "round.run:function",
            "wasi_snapshot_preview1.environ_get:function",
            "wasi_snapshot_preview1.environ_sizes_get:function",
            "wasi_snapshot_preview1.fd_prestat_dir_name:function",
            "wasi_snapshot_preview1.fd_prestat_get:function",
            "wasi_snapshot_preview1.fd_write:function",
            "wasi_snapshot_preview1.proc_exit:function",
        ]);
    });

    it("makes a program from a seed, the same each time, and another for another seed", async () => {
        const miner = await moduleUnderTest();
        const program = await programOf(miner, seed);
        expect(program.length).toBeGreaterThan(8 * 1024);
        expect(program.length).toBeLessThanOrEqual(33 * 1024);
        expect(toHex(await programOf(miner, seed))).toBe(toHex(program));
        const other = seed.slice();
        other[31] ^= 1;
        expect(toHex(await programOf(miner, other))).not.toBe(toHex(program));
        await expect(programOf(miner, seed.subarray(1))).rejects.toThrow("32 bytes");
    });

    it("runs only the program the round says is its own", async () => {
        const miner = await moduleUnderTest();
        const program = await programOf(miner, seed);
        const hash = await sha256(program);
        await expect(engineFor(miner, seed, hash)).resolves.toBeDefined();
        const other = hash.slice();
        other[0] ^= 1;
        await expect(engineFor(miner, seed, other)).rejects.toThrow(NOT_THE_ROUNDS);
    });

    it("finds the wins, and the smallest digest, that the same tries give worked a second way", async () => {
        const miner = await moduleUnderTest();
        const difficulty = 3;
        const account = 0x0123_4567_89ab_cdefn;
        const ticket = fromHex(ticketOf(seed, difficulty, account));
        const engine = await engineFor(miner, seed);
        const first = 5n;
        const run = engine.search(ticket, first, 40);

        // The second way.
        const compiled = await WebAssembly.compile(await programOf(miner, seed));
        const round = new WebAssembly.Instance(compiled, { env: { setRetval: () => {} } }).exports as unknown as { run(input: bigint): bigint; output_hi(): bigint };
        const tries = [];
        for (let nonce = first; tries.length < run.tried; nonce++) {
            const input = new DataView((await sha256(INPUT, ticket, le64(nonce))).buffer).getBigInt64(24, true);
            const low = round.run(input);
            const high = round.output_hi();
            tries.push({ nonce, digest: await sha256(FINAL, ticket, le64(nonce), le64(low), le64(high)) });
        }
        const won = tries.filter((t) => leadingZeroBits(t.digest) >= difficulty);
        expect(won.length).toBeGreaterThan(0);
        expect(run.tried).toBe(won.length >= MAX_WINS ? Number(won[MAX_WINS - 1].nonce - first) + 1 : 40);
        expect(run.wins.map((w) => [w.nonce, toHex(w.digest)])).toEqual(won.slice(0, MAX_WINS).map((w) => [w.nonce, toHex(w.digest)]));
        const best = [...tries].sort((a, b) => (toHex(a.digest) < toHex(b.digest) ? -1 : 1))[0];
        expect([run.best.nonce, toHex(run.best.digest)]).toEqual([best.nonce, toHex(best.digest)]);
        // What the page says a win weighs is not 0 for any of them.
        for (const win of run.wins) expect(rewardUnits(toHex(win.digest), difficulty)).toBeGreaterThan(0);

        // The same miner again, for another account: other digests.
        const others = engine.search(fromHex(ticketOf(seed, difficulty, account + 1n)), first, 40);
        expect(toHex(others.best.digest)).not.toBe(toHex(run.best.digest));
        // A nonce above 2^63 is a nonce like any other.
        const high = engine.search(ticket, (1n << 64n) - 2n, 40);
        expect(high.tried).toBe(2);
        expect(() => engine.search(ticket.subarray(1), 0n, 1)).toThrow("41 bytes");
    });
});
