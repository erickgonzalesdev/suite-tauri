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

export const api = {
  license: async () => {
    const response = await fetch(apiUrl("/api/license"));
    if (!response.ok) throw new Error(String(response.status));
    return response.json() as Promise<License>;
  },
};
