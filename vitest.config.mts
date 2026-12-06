import { fileURLToPath } from "node:url";
import { configDefaults, defineConfig } from "vitest/config";

export default defineConfig({
  oxc: { jsx: { runtime: "automatic" } },
  resolve: { alias: { "@": fileURLToPath(new URL(".", import.meta.url)) } },
  test: {
    environment: "jsdom",
    setupFiles: ["./tests/setup.ts"],
    // o Cantinho em Tauri tem os próprios testes
    exclude: [...configDefaults.exclude, "cantinho/**"],
    coverage: {
      provider: "v8",
      reporter: ["text", "html"],
      include: ["lib/**/*.ts", "components/SectionErrorBoundary.tsx"],
      exclude: ["lib/firebase.ts", "lib/firebase-admin.ts", "lib/google-drive.ts"],
    },
  },
});
