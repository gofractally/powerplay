import { createRoot } from "react-dom/client";
import { account, clientPlugin, dock, onlyInHome } from "@psibase/common-lib";
import type { Methods } from "./lib/plugin";
import { launchMode } from "./lib/launch";
import { App } from "./app";
import "./base.css";
import "./fonts/fonts.css";
import "./style.css";

const root = createRoot(document.getElementById("root")!);
const mode = launchMode(location);
if (mode === "preview") {
    root.render(
        <main className="offline preview">
            <h1>PoWer Play</h1>
            <p>Open PoWer Play in Home to load the machine and play.</p>
            <p>For practice, serve the built site on localhost. The inline preview blocks the artwork and mining worker.</p>
        </main>
    );
} else if (mode === "practice") {
    root.render(<App plugin={null} />);
} else if (!onlyInHome()) {
    void account.ready;
    void dock.ready.then((hello) => {
        const plugin = hello?.supervisor ? clientPlugin<Methods, Record<string, never>>() : null;
        root.render(<App plugin={plugin} signIn={plugin ? () => void account.signIn() : undefined} />);
    }).catch(() => root.render(<App plugin={null} />));
}
