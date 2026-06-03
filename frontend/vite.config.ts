import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { ViteMinifyPlugin } from "vite-plugin-minify";

export default defineConfig({
    plugins: [
        react(),
        ViteMinifyPlugin({}),
    ],

    build: {
        target: "esnext",
        cssMinify: true,
        chunkSizeWarningLimit: 1000,
        
        rolldownOptions: {
            output: {
                codeSplitting: {
                    minSize: 10000,
                    groups: [
                        {
                            name: "vendor-react",
                            test: /node_modules[\\/]react/,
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
        alias: [
            { find: "@", replacement: "/src" },
        ],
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
});
