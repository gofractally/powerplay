// Independent SHA-256 reference for the engine fixture and mock worker.
export async function sha256(...parts: Uint8Array[]) {
    const bytes = new Uint8Array(parts.reduce((length, part) => length + part.length, 0));
    let at = 0;
    for (const part of parts) {
        bytes.set(part, at);
        at += part.length;
    }
    return new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
}
