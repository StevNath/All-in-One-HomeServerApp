// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/preact";
import { afterEach, describe, expect, it, vi, beforeEach } from "vitest";
import { AppForm } from "./AppForm";
import { appAdd, appUpdate } from "../lib/ipc";
import type { AppDto } from "../lib/ipc";

vi.mock("../lib/ipc", () => ({
  appAdd: vi.fn(),
  appUpdate: vi.fn(),
}));

const mockAdd = vi.mocked(appAdd);
const mockUpdate = vi.mocked(appUpdate);

afterEach(cleanup);

beforeEach(() => {
  vi.clearAllMocks();
});

const dto = (over: Partial<AppDto> = {}): AppDto => ({
  id: "id-1",
  name: "Jellyfin",
  url: "http://192.168.1.10:8096",
  container: "jellyfin",
  openExternal: false,
  order: 0,
  status: "unknown",
  lastCheckedAt: null,
  metrics: null,
  ...over,
});

const fill = (label: RegExp | string, value: string) =>
  fireEvent.input(screen.getByLabelText(label), { target: { value } });

describe("AppForm", () => {
  it("rejects empty name without invoking", async () => {
    render(<AppForm mode="add" onSaved={() => {}} onCancel={() => {}} />);
    fill(/Alamat/, "192.168.1.10:8096");
    fireEvent.click(screen.getByRole("button", { name: "Simpan" }));
    expect(await screen.findByText("Nama wajib diisi")).toBeTruthy();
    expect(mockAdd).not.toHaveBeenCalled();
  });

  it("rejects empty url without invoking", async () => {
    render(<AppForm mode="add" onSaved={() => {}} onCancel={() => {}} />);
    fill("Nama", "Jellyfin");
    fireEvent.click(screen.getByRole("button", { name: "Simpan" }));
    expect(await screen.findByText("Alamat wajib diisi")).toBeTruthy();
    expect(mockAdd).not.toHaveBeenCalled();
  });

  it("valid add invokes appAdd with payload and calls onSaved", async () => {
    const app = dto();
    mockAdd.mockResolvedValue({ app });
    const onSaved = vi.fn();
    render(<AppForm mode="add" onSaved={onSaved} onCancel={() => {}} />);
    fill("Nama", "Jellyfin");
    fill(/Alamat/, "192.168.1.10:8096");
    fill(/Container/, "jellyfin");
    fireEvent.click(screen.getByLabelText("Selalu buka di browser eksternal"));
    fireEvent.click(screen.getByRole("button", { name: "Simpan" }));
    await waitFor(() => expect(onSaved).toHaveBeenCalledWith(app));
    expect(mockAdd).toHaveBeenCalledWith({
      name: "Jellyfin",
      url: "192.168.1.10:8096",
      container: "jellyfin",
      openExternal: true,
    });
  });

  it("renders server error near field", async () => {
    mockAdd.mockRejectedValue(new Error('An app named "Jellyfin" already exists'));
    render(<AppForm mode="add" onSaved={() => {}} onCancel={() => {}} />);
    fill("Nama", "Jellyfin");
    fill(/Alamat/, "http://x:1");
    fireEvent.click(screen.getByRole("button", { name: "Simpan" }));
    expect(await screen.findByText('An app named "Jellyfin" already exists')).toBeTruthy();
  });


  it("edit mode prefills initial values and sends only changed fields", async () => {
    const initial = dto({ openExternal: true });
    const updated = dto({ name: "Jellyfin 2", openExternal: true });
    mockUpdate.mockResolvedValue({ app: updated });
    const onSaved = vi.fn();
    render(<AppForm mode="edit" initial={initial} onSaved={onSaved} onCancel={() => {}} />);
    expect((screen.getByLabelText("Nama") as HTMLInputElement).value).toBe("Jellyfin");
    expect((screen.getByLabelText(/Alamat/) as HTMLInputElement).value).toBe("http://192.168.1.10:8096");
    expect((screen.getByLabelText(/Container/) as HTMLInputElement).value).toBe("jellyfin");
    expect((screen.getByLabelText("Selalu buka di browser eksternal") as HTMLInputElement).checked).toBe(true);
    fill("Nama", "Jellyfin 2");
    fireEvent.click(screen.getByRole("button", { name: "Simpan" }));
    await waitFor(() => expect(onSaved).toHaveBeenCalledWith(updated));
    expect(mockUpdate).toHaveBeenCalledWith({ id: "id-1", name: "Jellyfin 2" });
  });
});
