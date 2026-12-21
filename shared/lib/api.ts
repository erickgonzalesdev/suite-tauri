export type License = {
  enforced: boolean;
  allowed: boolean;
  mode: string;
  detail: string;
};

function apiUrl(path: string): string {
  if (location.protocol === "http:" || location.protocol === "https:") return path;
  const port = import.meta.env.VITE_API_PORT || "8091";
  return `http://127.0.0.1:${port}${path}`;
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
