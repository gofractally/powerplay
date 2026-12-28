/** Inline previews cannot load the cabinet artwork or start the mining worker. */
export function launchMode(page: Pick<Location, "protocol" | "pathname" | "hostname" | "search">) {
    if (page.protocol === "about:" && page.pathname === "srcdoc") return "preview";
    if (new URLSearchParams(page.search).get("practice") === "1") return "practice";
    return ["localhost", "127.0.0.1", "[::1]"].includes(page.hostname) ? "practice" : "home";
}
