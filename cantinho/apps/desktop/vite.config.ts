import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  // a política de conteúdo não aceita arquivos embutidos como data:
  build: { assetsInlineLimit: 0 },
});
