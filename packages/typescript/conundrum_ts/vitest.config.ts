import { defineConfig } from "vitest/config";

// Vitest reads this file before vite.config.ts. The tests cover plain logic, so they need no DOM.
export default defineConfig({
    test: {
        environment: "node",
        include: ["src/**/*.test.ts"],
    },
});
