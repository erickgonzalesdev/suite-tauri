import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import path from "node:path";
import { defineConfig } from "vite";

const api = "http://127.0.0.1:8093";

export default defineConfig({
  plugins: [svelte(), tailwindcss()],
  clearScreen: false,
  publicDir: "../public",
  envDir: ".",
  define: {
    "import.meta.env.VITE_API_PORT": JSON.stringify("8093"),
  },
  resolve: {
    alias: {
      $lib: path.resolve("../shared/lib"),
    },
  },
  server: {
    host: "127.0.0.1",
    port: 5173,
    strictPort: true,
    fs: { allow: [".."] },
    proxy: {
      "/api": api,
      "/up": api,
      "/preview": api,
    },
  },
});
