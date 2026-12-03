export type User = { email: string };
export type Todo = { id: number; title: string; done: boolean };
export type Note = { id: number; title: string; body: string };

export async function api<T>(path: string, init: RequestInit = {}): Promise<T> {
  const response = await fetch(path, { credentials: "same-origin", ...init });
  if (!response.ok) throw new Error(await response.text() || "Request failed");
  return response.json() as Promise<T>;
}

export async function form(path: string, data: Record<string, string> = {}): Promise<void> {
  const body = new URLSearchParams(data);
  const response = await fetch(path, {
    method: "POST",
    credentials: "same-origin",
    redirect: "manual",
    headers: { "x-csrf-token": csrf(), "content-type": "application/x-www-form-urlencoded" },
    body
  });
  if (!response.ok && response.type !== "opaqueredirect") throw new Error(await response.text() || "Request failed");
}

function csrf(): string { return document.querySelector('meta[name="csrf-token"]')?.getAttribute("content") || ""; }
