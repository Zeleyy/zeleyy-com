import { defineConfig, type UserConfig } from "vite";
import react from "@vitejs/plugin-react";
import path from "path";
import { ViteMinifyPlugin } from "vite-plugin-minify";

export default defineConfig((): UserConfig => ({
    plugins: [react({ compiler: true }), ViteMinifyPlugin({})],

    build: {
        target: "esnext",
        cssMinify: "lightningcss",
        cssCodeSplit: false,
        chunkSizeWarningLimit: 1000,
        sourcemap: false,

        rolldownOptions: {
            output: {
                strictExecutionOrder: true,
                codeSplitting: {
                    minSize: 15000,
                    groups: [
                        {
                            name: "vendor-react",
                            test: /node_modules[\\/](react|react-dom|scheduler)[\\/]/,
                            priority: 30,
                        },
                        {
                            name: "vendor-data",
                            test: /node_modules[\\/](@tanstack[\\/]react-query|zustand)[\\/]/,
                            priority: 20,
                        },
                        {
                            name: "vendor-others",
                            test: /node_modules/,
                            priority: 10,
                        },
                    ],
                },
            },
        },
    },

    resolve: {
        alias: [{ find: "@", replacement: path.resolve(import.meta.dirname, "./src") }],
    },

    server: {
        proxy: {
            "/api": {
                target: "http://127.0.0.1:8000",
                changeOrigin: true,
                secure: false,
            },
            "/static": {
                target: "http://127.0.0.1:8000",
                changeOrigin: true,
                secure: false,
            },
            "/data": {
                target: "http://127.0.0.1:8000",
                changeOrigin: true,
                secure: false,
            },
        },
    },
}));
