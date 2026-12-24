import { describe, expect, it } from "vitest";
import { validatePassword } from "./validate";

describe("validatePassword", () => {
  it("rejects under 8 chars", () => {
    expect(validatePassword("")).toBe("Password minimal 8 karakter");
    expect(validatePassword("1234567")).toBe("Password minimal 8 karakter");
  });

  it("accepts 8+ chars", () => {
    expect(validatePassword("12345678")).toBeNull();
    expect(validatePassword("longer-secret")).toBeNull();
  });
});
