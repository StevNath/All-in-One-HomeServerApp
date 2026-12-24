// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/preact";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Login } from "./Login";
import { authLogin, authSetup } from "../lib/ipc";
import { clearToken, getToken } from "../lib/session";

vi.mock("../lib/ipc", () => ({
  authSetup: vi.fn(),
  authLogin: vi.fn(),
}));

const mockSetup = vi.mocked(authSetup);
const mockLogin = vi.mocked(authLogin);

afterEach(() => {
  cleanup();
  mockSetup.mockReset();
  mockLogin.mockReset();
  clearToken();
});

const fill = (label: RegExp, value: string) =>
  fireEvent.input(screen.getByLabelText(label), { target: { value } });

describe("Login", () => {
  it("setup rejects short password and mismatched confirmation", async () => {
    render(<Login needsSetup onLoggedIn={() => {}} />);
    fill(/^Password/, "short");
    fill(/Konfirmasi/, "short");
    fireEvent.click(screen.getByRole("button", { name: "Buat Password" }));
    expect(await screen.findByText("Password minimal 8 karakter")).toBeTruthy();
    expect(mockSetup).not.toHaveBeenCalled();

    fill(/^Password/, "secret123");
    fill(/Konfirmasi/, "other1234");
    fireEvent.click(screen.getByRole("button", { name: "Buat Password" }));
    expect(await screen.findByText("Konfirmasi password tidak cocok")).toBeTruthy();
    expect(mockSetup).not.toHaveBeenCalled();
  });

  it("setup success stores token and calls onLoggedIn", async () => {
    mockSetup.mockResolvedValue({ sessionToken: "tok-setup" });
    const onLoggedIn = vi.fn();
    render(<Login needsSetup onLoggedIn={onLoggedIn} />);
    fill(/^Password/, "secret123");
    fill(/Konfirmasi/, "secret123");
    fireEvent.click(screen.getByRole("button", { name: "Buat Password" }));
    await waitFor(() => expect(onLoggedIn).toHaveBeenCalled());
    expect(mockSetup).toHaveBeenCalledWith("secret123");
    expect(getToken()).toBe("tok-setup");
  });

  it("login shows backend error banner and does not store token", async () => {
    mockLogin.mockRejectedValue(new Error("Incorrect password"));
    const onLoggedIn = vi.fn();
    render(<Login needsSetup={false} onLoggedIn={onLoggedIn} />);
    fill(/^Password/, "wrongpass");
    fireEvent.click(screen.getByRole("button", { name: "Masuk" }));
    expect(await screen.findByText("Incorrect password")).toBeTruthy();
    expect(onLoggedIn).not.toHaveBeenCalled();
    expect(getToken()).toBeNull();
  });

  it("login success stores token and calls onLoggedIn", async () => {
    mockLogin.mockResolvedValue({ sessionToken: "tok-login" });
    const onLoggedIn = vi.fn();
    render(<Login needsSetup={false} onLoggedIn={onLoggedIn} />);
    fill(/^Password/, "secret123");
    fireEvent.click(screen.getByRole("button", { name: "Masuk" }));
    await waitFor(() => expect(onLoggedIn).toHaveBeenCalled());
    expect(getToken()).toBe("tok-login");
  });
});
