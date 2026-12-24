// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/preact";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AppDto } from "../lib/ipc";
import { AppList } from "./AppList";

afterEach(cleanup);

const app = (over: Partial<AppDto>): AppDto => ({
  id: "id-1",
  name: "App",
  url: "http://localhost:8080",
  container: null,
  openExternal: false,
  order: 0,
  status: "unknown",
  lastCheckedAt: null,
  metrics: null,
  ...over,
});

describe("AppList", () => {
  it("renders apps sorted by order ascending", () => {
    const apps = [
      app({ id: "b", name: "Beta", order: 2 }),
      app({ id: "a", name: "Alpha", order: 1 }),
    ];
    render(<AppList apps={apps} onOpen={() => {}} />);
    const names = screen.getAllByText(/Alpha|Beta/).map((el) => el.textContent);
    expect(names).toEqual(["Alpha", "Beta"]);
  });

  it("status dot class reflects status", () => {
    const { container } = render(
      <AppList
        apps={[
          app({ id: "u", name: "Up", status: "up" }),
          app({ id: "d", name: "Down", status: "down" }),
          app({ id: "x", name: "Unknown", status: "unknown" }),
        ]}
        onOpen={() => {}}
      />,
    );
    expect(container.querySelector(".status-up")).not.toBeNull();
    expect(container.querySelector(".status-down")).not.toBeNull();
    expect(container.querySelector(".status-unknown")).not.toBeNull();
  });

  it("click card calls onOpen with app", () => {
    const onOpen = vi.fn();
    const a = app({ id: "a", name: "Alpha" });
    render(<AppList apps={[a]} onOpen={onOpen} />);
    fireEvent.click(screen.getByRole("button", { name: /Buka Alpha/ }));
    expect(onOpen).toHaveBeenCalledWith(a);
  });

  it("empty state when apps=[]", () => {
    render(<AppList apps={[]} onOpen={() => {}} />);
    expect(screen.getByText(/Belum ada app/)).toBeTruthy();
  });

  it("search filters by name case-insensitive", () => {
    render(
      <AppList
        apps={[
          app({ id: "a", name: "Alpha", order: 0 }),
          app({ id: "b", name: "Beta", order: 1 }),
        ]}
        onOpen={() => {}}
      />,
    );
    fireEvent.input(screen.getByLabelText("Cari app"), { target: { value: "ALP" } });
    expect(screen.getByText("Alpha")).toBeTruthy();
    expect(screen.queryByText("Beta")).toBeNull();
  });

  it("delete requires inline confirmation (Ya) before calling onDelete", () => {
    const onDelete = vi.fn();
    const a = app({ id: "a", name: "Alpha" });
    render(<AppList apps={[a]} onOpen={() => {}} onDelete={onDelete} />);
    fireEvent.click(screen.getByRole("button", { name: "Hapus Alpha" }));
    expect(onDelete).not.toHaveBeenCalled();
    expect(screen.getByText("Hapus?")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Batal" }));
    expect(onDelete).not.toHaveBeenCalled();
    expect(screen.queryByText("Hapus?")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Hapus Alpha" }));
    fireEvent.click(screen.getByRole("button", { name: "Ya" }));
    expect(onDelete).toHaveBeenCalledWith(a);
  });

  it("arrow keys move focus between card buttons", () => {
    const apps = [
      app({ id: "a", name: "Alpha", order: 0 }),
      app({ id: "b", name: "Beta", order: 1 }),
      app({ id: "c", name: "Gamma", order: 2 }),
    ];
    render(<AppList apps={apps} onOpen={() => {}} />);
    const alpha = screen.getByRole("button", { name: "Buka Alpha" });
    const beta = screen.getByRole("button", { name: "Buka Beta" });
    alpha.focus();
    fireEvent.keyDown(alpha, { key: "ArrowDown" });
    expect(document.activeElement).toBe(beta);
    fireEvent.keyDown(beta, { key: "ArrowUp" });
    expect(document.activeElement).toBe(alpha);
    // Edge: ArrowUp at top stays put.
    fireEvent.keyDown(alpha, { key: "ArrowUp" });
    expect(document.activeElement).toBe(alpha);
  });

  it("edit button calls onEdit with app", () => {
    const onEdit = vi.fn();
    const a = app({ id: "a", name: "Alpha" });
    render(<AppList apps={[a]} onOpen={() => {}} onEdit={onEdit} />);
    fireEvent.click(screen.getByRole("button", { name: "Edit Alpha" }));
    expect(onEdit).toHaveBeenCalledWith(a);
  });

  it("reorder buttons disabled at edges and emit full orderedIds", () => {
    const onReorder = vi.fn();
    const apps = [
      app({ id: "a", name: "Alpha", order: 0 }),
      app({ id: "b", name: "Beta", order: 1 }),
      app({ id: "c", name: "Gamma", order: 2 }),
    ];
    render(<AppList apps={apps} onOpen={() => {}} onReorder={onReorder} />);
    const upA = screen.getByRole("button", { name: "Naikkan Alpha" }) as HTMLButtonElement;
    const downC = screen.getByRole("button", { name: "Turunkan Gamma" }) as HTMLButtonElement;
    expect(upA.disabled).toBe(true);
    expect(downC.disabled).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: "Turunkan Alpha" }));
    expect(onReorder).toHaveBeenCalledWith(["b", "a", "c"]);
    fireEvent.click(screen.getByRole("button", { name: "Naikkan Gamma" }));
    expect(onReorder).toHaveBeenCalledWith(["a", "c", "b"]);
  });
});
