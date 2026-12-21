export type License = {
  enforced: boolean;
  allowed: boolean;
  mode: string;
  detail: string;
};

function apiUrl(path: string): string {
  if (location.protocol === "http:" || location.protocol === "https:") return path;
  return `http://127.0.0.1:8091${path}`;
}

export const api = {
  license: async () => {
    const response = await fetch(apiUrl("/api/license"));
    if (!response.ok) throw new Error(String(response.status));
    return response.json() as Promise<License>;
  },
  host: async () => {
    const response = await fetch(apiUrl("/api/host"));
    if (!response.ok) throw new Error(String(response.status));
    return response.json() as Promise<{ kind: string; id: string; path: string }>;
  },
};
