import { describe, expect, it } from "vitest";
import { formatBytes, formatCpu } from "./format";

describe("formatCpu", () => {
  it("null and non-finite → null", () => {
    expect(formatCpu(null)).toBeNull();
    expect(formatCpu(NaN)).toBeNull();
    expect(formatCpu(Infinity)).toBeNull();
  });

  it("one decimal with percent", () => {
    expect(formatCpu(0)).toBe("0.0%");
    expect(formatCpu(12.34)).toBe("12.3%");
    expect(formatCpu(100)).toBe("100.0%");
  });
});

describe("formatBytes", () => {
  it("0 and negative and non-finite → 0 B", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(-1)).toBe("0 B");
    expect(formatBytes(NaN)).toBe("0 B");
    expect(formatBytes(Infinity)).toBe("0 B");
  });

  it("bytes < 1024 shown as integer", () => {
    expect(formatBytes(1)).toBe("1 B");
    expect(formatBytes(1023)).toBe("1023 B");
  });

  it("KB/MB/GB with one decimal", () => {
    expect(formatBytes(1024)).toBe("1.0 KB");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(formatBytes(1048576)).toBe("1.0 MB");
    expect(formatBytes(3 * 1024 * 1024 * 1024)).toBe("3.0 GB");
  });

  it("TB and beyond saturates at TB", () => {
    expect(formatBytes(1024 ** 4)).toBe("1.0 TB");
    expect(formatBytes(2 * 1024 ** 4)).toBe("2.0 TB");
  });
});
