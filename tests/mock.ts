// Keep globals local to a single test. Access descriptors directly because an
// opaque-origin frame may throw just by reading a storage property.
const saved = new Map<string, PropertyDescriptor | undefined>();
function stubGlobal(name: string, value: unknown) {
    if (!saved.has(name)) saved.set(name, Object.getOwnPropertyDescriptor(globalThis, name));
    Object.defineProperty(globalThis, name, { configurable: true, writable: true, value });
}
function unstubAllGlobals() {
    for (const [name, original] of saved) {
        if (original) Object.defineProperty(globalThis, name, original);
        else Reflect.deleteProperty(globalThis, name);
    }
    saved.clear();
}
function fn<T extends unknown[], R>(original?: (...args: T) => R) {
    const spy = Object.assign((...args: T) => {
        spy.calls++;
        return original?.(...args);
    }, { calls: 0 });
    return spy;
}

// The clock tests exercise Date.now and one-shot timers in an isolated frame.
const now = Date.now;
let instant = 0, sequence = 0;
const pending = new Map<number, { when: number; run: () => void }>();
function useFakeTimers() {
    instant = now();
    Date.now = () => instant;
    stubGlobal("setTimeout", (run: (...args: unknown[]) => void, wait = 0, ...args: unknown[]) => {
        const id = ++sequence;
        pending.set(id, { when: instant + Math.max(0, wait), run: () => run(...args) });
        return id;
    });
    stubGlobal("clearTimeout", (id: number) => pending.delete(id));
}
function useRealTimers() {
    Date.now = now;
    pending.clear();
    unstubAllGlobals();
}
async function runAllTimersAsync() {
    await Promise.resolve();
    let remaining = 1000;
    while (pending.size) {
        if (!remaining--) throw Error("Test timer never settled");
        const [id, task] = [...pending].sort((a, b) => a[1].when - b[1].when)[0];
        pending.delete(id);
        instant = Math.max(instant, task.when);
        task.run();
        await Promise.resolve();
    }
}
export const vi = {
    fn, stubGlobal, unstubAllGlobals, useFakeTimers, useRealTimers,
    setSystemTime(ms: number) { instant = ms; }, runAllTimersAsync,
};
