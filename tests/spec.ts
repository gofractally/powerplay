// Small standalone suite runner shared by the Node and browser test entries.
type Work = () => unknown;
type Test = { name: string; run: Work; cleanup: Work[] };
const suites = new Map<string, { tests: Test[]; skip: string }>();
let assertions = 0;

function equal(a: any, b: any, partial = false): boolean {
    if (Object.is(a, b)) return true;
    if (a === null || b === null || typeof a !== "object" || typeof b !== "object") return false;
    if (Array.isArray(a) !== Array.isArray(b)) return false;
    const keys = Object.keys(b);
    if ((!partial || Array.isArray(b)) && keys.length !== Object.keys(a).length) return false;
    return keys.every(k => Object.hasOwn(a, k) && equal(a[k], b[k], partial));
}
function show(value: unknown) {
    try {
        return (JSON.stringify(value, (_k, v) => typeof v === "bigint" ? v + "n" : v) ?? String(value)).slice(0, 350);
    } catch { return String(value); }
}
function matches(error: unknown, message?: string | RegExp) {
    const text = error instanceof Error ? error.message : String(error);
    return message === undefined || (typeof message === "string" ? text.includes(message) : message.test(text));
}
function check(value: any, negative = false) {
    const assert = (ok: boolean, label: string) => {
        assertions++;
        if (negative === ok) throw Error("Expected " + show(value) + (negative ? " not " : " ") + label);
    };
    return {
        get not(): ReturnType<typeof check> { return check(value, !negative); },
        toEqual: (v: unknown) => assert(equal(value, v), "to equal " + show(v)),
        toMatchObject: (v: unknown) => assert(equal(value, v, true), "to match " + show(v)),
        toBe: (v: unknown) => assert(Object.is(value, v), "to be " + show(v)),
        toBeLessThan: (v: number) => assert(value < v, "to be less than " + v),
        toBeLessThanOrEqual: (v: number) => assert(value <= v, "to be at most " + v),
        toBeGreaterThan: (v: number) => assert(value > v, "to be greater than " + v),
        toBeGreaterThanOrEqual: (v: number) => assert(value >= v, "to be at least " + v),
        toBeCloseTo: (v: number, digits = 2) => assert(Math.abs(value - v) < .5 * 10 ** -digits, "to be close to " + v),
        toBeNull: () => assert(value === null, "to be null"),
        toBeUndefined: () => assert(value === undefined, "to be undefined"),
        toHaveLength: (n: number) => assert(value.length === n, "to have length " + n),
        toHaveBeenCalled: () => assert(value.calls > 0, "to have been called"),
        toHaveBeenCalledOnce: () => assert(value.calls === 1, "to have been called once"),
        toHaveBeenCalledTimes: (n: number) => assert(value.calls === n, "to have been called " + n + " times"),
        toThrow: (message?: string | RegExp) => {
            try { value(); }
            catch (e) { return assert(matches(e, message), "to throw " + message + ", got " + e); }
            assert(false, "to throw");
        },
        rejects: {
            async toThrow(message?: string | RegExp) {
                try { await value; }
                catch (e) { return assert(matches(e, message), "to reject with " + message + ", got " + e); }
                assert(false, "to reject");
            },
        },
        resolves: {
            async toBeDefined() { assert((await value) !== undefined, "to resolve to a defined value"); },
        },
    };
}

export function suite(file: string, skip = "") {
    const tests: Test[] = [];
    suites.set(file, { tests, skip });
    let group = "";
    const cleanup: Work[] = [];
    const add = (label: string, run: Work) =>
        tests.push({ name: group + " › " + label, run, cleanup: [...cleanup].reverse() });
    return {
        expect: check,
        describe(label: string, define: () => void) {
            const count = cleanup.length;
            group = label;
            define();
            cleanup.length = count;
            group = "";
        },
        afterEach: (fn: Work) => cleanup.push(fn),
        it: Object.assign(add, {
            each: (values: number[]) => (label: string, run: (n: number) => unknown) => {
                for (const n of values) add(label.replace("%i", String(n)), () => run(n));
            },
        }),
    };
}

export async function once(discover = false, filter?: [string, string][]) {
    const results = [];
    const errors: string[] = [];
    assertions = 0;
    const start = performance.now();
    for (const [name, entry] of suites) {
        const tests = discover || filter === undefined ? entry.tests : entry.tests.filter(
            test => filter.some(([suite, label]) => suite === name && label === test.name)
        );
        if (!tests.length) continue;
        if (discover) {
            results.push({
                name, checks: tests.map(test => ({ name: test.name })), assertions: 0, skipped: 0,
                total: tests.length, passed: 0, ms: 0,
            });
            continue;
        }
        const skip = entry.skip;
        const began = performance.now();
        const before = assertions;
        const checks = [];
        for (const test of tests) {
            if (skip) {
                checks.push({ name: test.name, skipped: true, assertions: 0, error: "" });
                continue;
            }
            const count = assertions;
            const failures = [];
            try {
                await test.run();
                if (count === assertions) throw Error("No assertions were made");
            } catch (e) { failures.push(String(e)); }
            for (const end of test.cleanup) {
                try { await end(); } catch (e) { failures.push(String(e)); }
            }
            const error = failures.join(" · ");
            if (error) errors.push(name + " › " + test.name + " — " + error);
            checks.push({ name: test.name, assertions: assertions - count, error });
        }
        results.push({
            name, checks, assertions: assertions - before, skipped: skip ? tests.length : 0, skipReason: skip,
            passed: skip ? 0 : checks.filter(t => !t.error).length, total: skip ? 0 : checks.length, ms: performance.now() - began,
        });
    }
    const total = results.reduce((n, x) => n + x.total, 0);
    const skipped = results.reduce((n, x) => n + x.skipped, 0);
    return { ms: performance.now() - start, total, skipped, assertions, passed: discover ? 0 : total - errors.length, failed: errors.length, errors, suites: results };
}
