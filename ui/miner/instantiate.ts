// This reactor is compiled by PsiDE for wasm32-wasip1. Give it an empty
// environment, no files and no access to the browser outside its imports.
export async function instantiateWorker(module: WebAssembly.Module, round: WebAssembly.ModuleImports) {
    let memory: WebAssembly.Memory;
    const wasi = {
        environ_sizes_get(count: number, bytes: number) {
            const view = new DataView(memory.buffer);
            view.setUint32(count, 0, true);
            view.setUint32(bytes, 0, true);
            return 0;
        },
        environ_get() { return 0; },
        fd_prestat_get() { return 8; }, // EBADF
        fd_prestat_dir_name() { return 8; },
        fd_write() { return 8; },
        proc_exit(code: number) { throw new Error("Worker exited with status " + code); },
    };
    const instance = await WebAssembly.instantiate(module, { round, wasi_snapshot_preview1: wasi });
    memory = instance.exports.memory as WebAssembly.Memory;
    const initialize = instance.exports._initialize;
    if (typeof initialize === "function") initialize();
    return instance;
}
