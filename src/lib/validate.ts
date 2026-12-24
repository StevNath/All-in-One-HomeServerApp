export function validatePassword(pw: string): string | null {
  if (pw.length < 8) return "Password minimal 8 karakter";
  return null;
}
