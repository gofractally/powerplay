import { suite } from "./spec";
import { launchMode } from "../ui/lib/launch";
const { describe, expect, it } = suite("launch");

describe("Launching PoWer Play", () => {
    it("keeps the inline preview separate from practice and Home", () => {
        expect(launchMode(new URL("about:srcdoc"))).toEqual("preview");
        expect(launchMode(new URL("http://localhost:8080/"))).toEqual("practice");
        expect(launchMode(new URL("https://play.example/?practice=1"))).toEqual("practice");
        expect(launchMode(new URL("https://play.example/srcdoc"))).toEqual("home");
    });
});
