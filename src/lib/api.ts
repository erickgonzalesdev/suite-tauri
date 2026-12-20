export type Note = {
  id: string;
  title: string;
  body: string;
  updated_at: number;
};

export type License = {
  enforced: boolean;
  allowed: boolean;
  mode: string;
  detail: string;
};

function apiUrl(path: string): string {
  const desktop = "__TAURI_INTERNALS__" in window;
  return desktop ? `http://127.0.0.1:8091${path}` : path;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(apiUrl(path), init);
  if (!response.ok) throw new Error(String(response.status));
  if (response.status === 204) return undefined as T;
  return response.json() as Promise<T>;
}

export const api = {
  license: () => request<License>("/api/license"),
  notes: () => request<Note[]>("/api/notes"),
  note: (id: string) => request<Note>(`/api/notes/${id}`),
  create: (title: string, body: string) =>
    request<Note>("/api/notes", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ title, body }),
    }),
  save: (id: string, title: string, body: string) =>
    request<Note>(`/api/notes/${id}`, {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ title, body }),
    }),
  remove: (id: string) => request<void>(`/api/notes/${id}`, { method: "DELETE" }),
};
