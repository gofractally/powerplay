import { createRoot } from "react-dom/client";
import { account, clientPlugin, dock, onlyInHome } from "@psibase/common-lib";
import type { Methods } from "./lib/plugin";
import { App } from "./app";
import "./base.css";
import "./fonts/fonts.css";
import "./style.css";

const root = createRoot(document.getElementById("root")!);
const practice = new URLSearchParams(location.search).get("practice") === "1";
const local = ["localhost", "127.0.0.1", "[::1]"].includes(location.hostname);
if (practice || local) {
    root.render(<App plugin={null} />);
} else if (!onlyInHome()) {
    void account.ready;
    void dock.ready.then((hello) => {
        const plugin = hello?.supervisor ? clientPlugin<Methods, Record<string, never>>() : null;
        root.render(<App plugin={plugin} signIn={plugin ? () => void account.signIn() : undefined} />);
    }).catch(() => root.render(<App plugin={null} />));
}
