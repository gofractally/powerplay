// Only the tests and their subject modules are loaded. No app, worker or service is started.
import { once } from "./spec";
import "./launch.test";
import "./counts.test";
import "./rounds.test";
import "./waiting.test";
import "./audio.test";
import "./batch.test";
import "./points.test";
import "./spin.test";
import "./search.test";
import "./engine.test";

const host = globalThis as typeof globalThis & {
    __psideTests?: unknown;
    __psideFilter?: [string, string][];
    __psideDiscover?: boolean;
};
const report = await once(host.__psideDiscover, host.__psideFilter);
host.__psideTests = { ...report, status: report.failed ? "failed" : "passed" };
