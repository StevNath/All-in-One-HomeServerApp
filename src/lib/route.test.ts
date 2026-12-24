import { describe, expect, it } from "vitest";
import { decideRoute } from "./route";

describe("decideRoute", () => {
  it("needsSetup wins → setup", () => {
    expect(decideRoute({ needsSetup: true, hasToken: false, tokenValid: false })).toBe("setup");
    expect(decideRoute({ needsSetup: true, hasToken: true, tokenValid: true })).toBe("setup");
  });

  it("missing or invalid token → login", () => {
    expect(decideRoute({ needsSetup: false, hasToken: false, tokenValid: false })).toBe("login");
    expect(decideRoute({ needsSetup: false, hasToken: true, tokenValid: false })).toBe("login");
    expect(decideRoute({ needsSetup: false, hasToken: false, tokenValid: true })).toBe("login");
  });

  it("valid session → dashboard", () => {
    expect(decideRoute({ needsSetup: false, hasToken: true, tokenValid: true })).toBe("dashboard");
  });
});
