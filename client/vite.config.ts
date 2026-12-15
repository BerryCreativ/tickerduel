import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// GitHub Pages serves the site from /tickerduel/. Local dev stays at /.
const base = process.env.GITHUB_PAGES === "true" ? "/tickerduel/" : "/";

export default defineConfig({
  base,
  plugins: [react()],
  resolve: {
    alias: {
      buffer: "buffer",
    },
  },
  define: {
    "process.env": {},
  },
});
