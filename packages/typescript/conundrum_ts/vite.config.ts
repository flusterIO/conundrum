import { defineConfig, defaultExclude } from "vitest/config";
import dts from "vite-plugin-dts";
import tsconfigPaths from "vite-tsconfig-paths";
import react from "@vitejs/plugin-react";
import path from "path";

const isProd = process.env.CDRM_PROD_BUILD === "true";

console.log("isProd: ", isProd);

export default defineConfig({
    plugins: [
        react(),
        tsconfigPaths(),
        dts({
            insertTypesEntry: true,
            copyDtsFiles: true,
        }),
    ],
    build: {
        outDir: "dist",
        commonjsOptions: {
            transformMixedEsModules: true,
            sourceMap: true,
        },
        sourcemap: true,
        emptyOutDir: true,
        minify: isProd,
        cssMinify: isProd ? "lightningcss" : undefined,
        lib: {
            entry: {
                main: path.resolve(__dirname, "./src/initialize_conundrum_web.ts"),
                framework: path.resolve(__dirname, "./src/code_gen/index.ts"),
                methods: path.resolve(__dirname, "./src/methods.ts"),
                providersNext: path.resolve(__dirname, "./src/providers/next/index.ts"),
                pathUtils: path.resolve(__dirname, "./src/path__utils/index.ts"),
                uiBlog: path.resolve(__dirname, "./src/prebuilt_ui/blog/index.ts"),
                schemas: path.resolve(__dirname, "./src/database/index.ts"),
                architecture: path.resolve(__dirname, "./src/architecture/index.ts"),
                server: path.resolve(__dirname, "./src/server/index.ts"),
                uiBlogSSR: path.resolve(
                    __dirname,
                    "./src/prebuilt_ui/blog/index_ssr.ts",
                ),
                codegenTypeshare: path.resolve(
                    __dirname,
                    "./src/code_gen/typeshare/conundrum.ts",
                ),
                codegenTypeshareServer: path.resolve(
                    __dirname,
                    "./src/code_gen/typeshare_server/conundrum_server_rs.ts",
                ),
                codegenTypeshareDb: path.resolve(
                    __dirname,
                    "./src/code_gen/typeshare_db/conundrum_db.ts",
                ),
                codegenDocgen: path.resolve(
                    __dirname,
                    "./src/code_gen/docgen/index.ts",
                ),
            },
            // .mjs/.cjs so Node reads each format correctly without a "type" field (a
            // CommonJS file named .js inside a "type": "module" package, or the reverse,
            // fails to load).
            fileName(format, entryName) {
                return `${entryName}.${format === "es" ? "mjs" : "cjs"}`;
            },
            name: "@conundrum/ts",
        },
        rollupOptions: {
            // Node built-ins (`node:sqlite`, `node:fs`) stay imports, for the server entry.
            external: ["react", "react-dom", "react/jsx-runtime", /^node:/],
            output: {
                globals: {
                    react: "React",
                    "react-dom": "ReactDOM",
                    "react/jsx-runtime": "jsxRuntime",
                },
            },
        },
    },
    resolve: {
        alias: {
            path: "path-browserify",
            "@": path.resolve(__dirname, "./src/core"),
            "#": path.resolve(__dirname, "./src/features"),
        },
    },
    test: {
        globals: true,
        environment: "jsdom",
        setupFiles: ["./vitest.setup.ts"],
        exclude: [...defaultExclude],
        coverage: {
            provider: "v8",
            reporter: ["text", "json", "html"],
        },
    },
});
