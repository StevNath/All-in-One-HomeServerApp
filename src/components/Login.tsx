import { useState } from "preact/hooks";
import { authLogin, authSetup } from "../lib/ipc";
import { setToken } from "../lib/session";
import { validatePassword } from "../lib/validate";

interface LoginProps {
  needsSetup: boolean;
  onLoggedIn: () => void;
}

const errText = (err: unknown) => (err instanceof Error ? err.message : String(err));

export function Login({ needsSetup, onLoggedIn }: LoginProps) {
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [fieldErr, setFieldErr] = useState<string | null>(null);
  const [banner, setBanner] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function submit(e: Event) {
    e.preventDefault();
    setFieldErr(null);
    setBanner(null);
    if (needsSetup) {
      const invalid = validatePassword(password);
      if (invalid) {
        setFieldErr(invalid);
        return;
      }
      if (password !== confirm) {
        setFieldErr("Konfirmasi password tidak cocok");
        return;
      }
    }
    setBusy(true);
    try {
      const res = needsSetup ? await authSetup(password) : await authLogin(password);
      setToken(res.sessionToken);
      onLoggedIn();
    } catch (err) {
      setBanner(errText(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <form class="app-form login-card glass" onSubmit={submit} noValidate>
      <h1>HomeServer App</h1>
      <p class="field-hint">
        {needsSetup
          ? "Buat password untuk mengunci aplikasi ini (min. 8 karakter)."
          : "Masukkan password untuk membuka aplikasi."}
      </p>
      {banner && (
        <p class="banner-error" role="alert">
          {banner}
        </p>
      )}
      <label>
        Password
        <input
          type="password"
          value={password}
          onInput={(e) => setPassword((e.target as HTMLInputElement).value)}
          aria-invalid={fieldErr ? "true" : undefined}
        />
      </label>
      {needsSetup && (
        <label>
          Konfirmasi password
          <input
            type="password"
            value={confirm}
            onInput={(e) => setConfirm((e.target as HTMLInputElement).value)}
            aria-invalid={fieldErr ? "true" : undefined}
          />
        </label>
      )}
      {fieldErr && (
        <p class="error" role="alert">
          {fieldErr}
        </p>
      )}
      <div class="panel-actions">
        <button type="submit" disabled={busy}>
          {busy ? "Memproses..." : needsSetup ? "Buat Password" : "Masuk"}
        </button>
      </div>
    </form>
  );
}
