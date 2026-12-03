import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({
  root: "web/client",
  plugins: [tailwindcss(), svelte()],
  build: {
    outDir: "../static",
    emptyOutDir: false,
    assetsDir: "assets",
    rollupOptions: { output: { entryFileNames: "app.js", assetFileNames: "app.[ext]" } }
  }
});
